//! Keep the passed-win flags (same-turn and riichi furiten) on the mjai
//! replay path.
//!
//! A player who lets a tile they wait on go by may not win on a discard until
//! their own next one, nor for the rest of the hand once in riichi — also when
//! that tile could not be won on for want of a yaku. riichienv-core 0.4.8
//! keeps track of it (`missed_agari_doujun`, `missed_agari_riichi`) only when
//! it steps the game itself; `apply_mjai_event` never sets the flags, so it
//! went on offering a ron the server does not. Seen in a real match: a yakuless 6s went by, the next player threw a 9s that did have
//! a yaku, and the bot called a ron nobody had offered.
//!
//! [`note_4p`] / [`note_3p`] are called before each event is applied: that a
//! tile went by is known when play moves on from it.

use riichienv_core::hand_evaluator::HandEvaluator;
use riichienv_core::hand_evaluator_3p::HandEvaluator3P;
use riichienv_core::replay::MjaiEvent;
use riichienv_core::state::GameState;
use riichienv_core::state_3p::GameState3P;

macro_rules! note {
    ($state:ident, $seat:ident, $ev:ident, $eval:ident) => {{
        let Some(us) = $state.players.get_mut($seat as usize) else {
            return;
        };
        match $ev {
            MjaiEvent::StartKyoku { .. } => {
                us.missed_agari_doujun = false;
                us.missed_agari_riichi = false;
            }
            MjaiEvent::Dahai { actor, .. } if *actor == $seat as usize => {
                us.missed_agari_doujun = false;
            }
            // Play moves on from the last discard (or robbed kan): nobody won
            // on it.
            MjaiEvent::Tsumo { .. }
            | MjaiEvent::Chi { .. }
            | MjaiEvent::Pon { .. }
            | MjaiEvent::Kan { .. } => {
                let Some((from, tile)) = $state.last_discard else {
                    return;
                };
                if from == $seat || us.hand.len() % 3 != 1 {
                    return;
                }
                let waits = $eval::new(us.hand.clone(), us.melds.clone()).get_waits_u8();
                if waits.contains(&(tile / 4)) {
                    us.missed_agari_doujun = true;
                    us.missed_agari_riichi |= us.riichi_declared;
                }
            }
            _ => {}
        }
    }};
}

/// Note for `seat` what `ev`, about to be applied, says about the tile before.
pub fn note_4p(state: &mut GameState, seat: u8, ev: &MjaiEvent) {
    note!(state, seat, ev, HandEvaluator)
}

/// 3-player twin of [`note_4p`].
pub fn note_3p(state: &mut GameState3P, seat: u8, ev: &MjaiEvent) {
    note!(state, seat, ev, HandEvaluator3P)
}

#[cfg(test)]
mod tests {
    use super::*;
    use riichienv_core::action::ActionType;
    use riichienv_core::rule::GameRule;
    use riichienv_core::state::legal_actions::GameStateLegalActions;
    use riichienv_core::state_3p::legal_actions::GameState3PLegalActions;

    const JUNK: &str = r#"["1m","9m","1p","9p","1s","9s","E","S","W","N","P","F","C"]"#;
    /// Waits on 6s and 9s with no yaku but the outside hand a 9s makes.
    const OURS_3P: &str =
        r#"["9m","9m","9m","1p","2p","3p","7p","8p","9p","7s","8s","E","E"]"#;

    struct Table(GameState3P);

    impl Table {
        fn new() -> Self {
            let mut t = Table(GameState3P::new(0, true, None, 0, GameRule::default_tenhou()));
            t.feed(r#"{"type":"start_game","names":["a","b","c"]}"#);
            t.feed(&format!(
                r#"{{"type":"start_kyoku","bakaze":"S","dora_marker":"2m","kyoku":2,"honba":0,
                     "kyotaku":0,"oya":1,"scores":[35000,35000,35000],
                     "tehais":[{OURS_3P},{JUNK},{JUNK}]}}"#
            ));
            t
        }

        fn feed(&mut self, line: &str) {
            let ev: MjaiEvent = serde_json::from_str(line).expect("valid mjai event");
            note_3p(&mut self.0, 0, &ev);
            self.0.apply_mjai_event(ev);
        }

        fn turn(&mut self, actor: u8, pai: &str) {
            self.feed(&format!(r#"{{"type":"tsumo","actor":{actor},"pai":"{pai}"}}"#));
            self.feed(&format!(
                r#"{{"type":"dahai","actor":{actor},"pai":"{pai}","tsumogiri":true}}"#
            ));
        }

        fn can_ron(&self) -> bool {
            let legal = self.0._get_legal_actions_internal(0);
            legal.iter().any(|a| a.action_type == ActionType::Ron)
        }
    }

    /// As it happened: the 6s has no yaku, the 9s after it cannot be won on.
    #[test]
    fn a_wait_that_went_by_without_a_yaku_blocks_the_next_ron() {
        let mut t = Table::new();
        t.turn(1, "6s");
        assert!(!t.can_ron(), "no yaku");
        t.turn(2, "9s");
        assert!(!t.can_ron(), "furiten until our own discard");

        // Our own discard ends it.
        t.turn(0, "W");
        t.turn(1, "9s");
        assert!(t.can_ron());
        // Let go by, it blocks the one after it as well.
        t.turn(2, "9s");
        assert!(!t.can_ron());
    }

    /// Without a wait going by nothing changes.
    #[test]
    fn other_tiles_block_nothing() {
        let mut t = Table::new();
        t.turn(1, "5p");
        t.turn(2, "9s");
        assert!(t.can_ron());
    }

    /// In riichi it lasts for the rest of the hand, and not into the next.
    #[test]
    fn in_riichi_it_lasts_until_the_next_hand() {
        let mut state = GameState::new(0, true, None, 0, GameRule::default_tenhou());
        let ours = r#"["2m","3m","4m","5m","6m","7m","2p","3p","4p","6p","7p","5s","5s"]"#;
        let feed = |state: &mut GameState, line: &str| {
            let ev: MjaiEvent = serde_json::from_str(line).expect("valid mjai event");
            note_4p(state, 0, &ev);
            state.apply_mjai_event(ev);
        };
        let start = format!(
            r#"{{"type":"start_kyoku","bakaze":"E","dora_marker":"2m","kyoku":1,"honba":0,
                 "kyotaku":0,"oya":0,"scores":[25000,25000,25000,25000],
                 "tehais":[{ours},{JUNK},{JUNK},{JUNK}]}}"#
        );
        feed(&mut state, r#"{"type":"start_game","names":["a","b","c","d"]}"#);
        feed(&mut state, &start);
        let turn = |actor: u8, pai: &str| {
            [
                format!(r#"{{"type":"tsumo","actor":{actor},"pai":"{pai}"}}"#),
                format!(r#"{{"type":"dahai","actor":{actor},"pai":"{pai}","tsumogiri":true}}"#),
            ]
        };
        let can_ron = |state: &GameState| {
            let legal = state._get_legal_actions_internal(0);
            legal.iter().any(|a| a.action_type == ActionType::Ron)
        };
        feed(&mut state, r#"{"type":"tsumo","actor":0,"pai":"W"}"#);
        feed(&mut state, r#"{"type":"reach","actor":0}"#);
        feed(&mut state, r#"{"type":"dahai","actor":0,"pai":"W","tsumogiri":true}"#);
        feed(&mut state, r#"{"type":"reach_accepted","actor":0}"#);
        turn(1, "5p").iter().for_each(|l| feed(&mut state, l));
        assert!(can_ron(&state));
        for (actor, pai) in [(2, "E"), (3, "E"), (0, "S"), (1, "8p")] {
            turn(actor, pai).iter().for_each(|l| feed(&mut state, l));
        }
        assert!(!can_ron(&state), "passed once in riichi");

        feed(&mut state, r#"{"type":"end_kyoku"}"#);
        feed(&mut state, &start);
        assert!(!state.players[0].missed_agari_riichi && !state.players[0].missed_agari_doujun);
    }
}

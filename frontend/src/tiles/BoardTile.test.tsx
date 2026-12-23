import type { ReactNode } from 'react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { render } from '@testing-library/react'

vi.mock('react-i18next', () => ({
  useTranslation: () => ({ t: (key: string) => key }),
}))
vi.mock('@/components/Mahgen', () => ({ Mahgen: ({ seq }: { seq: string }) => <i>{seq}</i> }))
vi.mock('@/components/TileFrame', () => ({
  TileFrame: ({ children }: { children: ReactNode }) => <div>{children}</div>,
}))

import { BoardTile } from './BoardTile'
import { useGameStore } from '@/stores/gameStore'
import type { GameStateSnapshot, MahgenView } from '@/types'

/** Draws the table of a game with this many players, seen from the first seat. */
function draw(players: number) {
  vi.stubGlobal(
    'ResizeObserver',
    class {
      private seen: () => void
      constructor(seen: () => void) {
        this.seen = seen
      }
      observe() {
        this.seen()
      }
      disconnect() {}
    },
  )
  vi.spyOn(HTMLElement.prototype, 'getBoundingClientRect').mockReturnValue({
    width: 600,
    height: 600,
  } as DOMRect)
  useGameStore.setState({
    game: {
      num_players: players,
      our_seat: 0,
      oya: 0,
      current_player: 0,
      bakaze: 'E',
      kyoku: 1,
      honba: 0,
      kyotaku: 0,
      players: Array.from({ length: players }, () => ({ score: 25_000, riichi_declared: false })),
    } as unknown as GameStateSnapshot,
    view: {
      num_players: players,
      dora_indicators: '1m',
      players: Array.from({ length: players }, (_, seat) => ({ seat, hand: '1m', river: '', melds: [] })),
    } as unknown as MahgenView,
  })
  return render(<BoardTile bp="lg" />).container
}

describe('BoardTile', () => {
  afterEach(() => {
    useGameStore.setState({ game: null, view: null })
    vi.unstubAllGlobals()
    vi.restoreAllMocks()
  })

  it('makes room above the player opposite for the dora, where there is one', () => {
    const four = draw(4)
    expect(four.querySelector('.board-square--four .board-dora')).toBeTruthy()
    expect(four.querySelectorAll('.board-seat--top')).toHaveLength(1)
  })

  it('keeps the dora in the corner with three players', () => {
    const three = draw(3)
    expect(three.querySelector('.board-dora')).toBeTruthy()
    expect(three.querySelector('.board-square--four')).toBeNull()
    expect(three.querySelector('.board-seat--top')).toBeNull()
  })
})

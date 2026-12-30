// Rank-distribution pie chart. One slice per rank (3 for sanma-only, 4
// otherwise). Uses Tailwind CSS variables for chart colour tokens to
// match the existing theme.

import { useTranslation } from 'react-i18next'
import { Cell, Pie, PieChart, ResponsiveContainer, Tooltip } from 'recharts'

const COLORS = [
  'var(--color-chart-1)',
  'var(--color-chart-2)',
  'var(--color-chart-3)',
  'var(--color-chart-4)',
]

export function RankPieChart({ counts }: { counts: number[] }) {
  const { t } = useTranslation()
  const total = counts.reduce((a, b) => a + b, 0)

  if (total === 0) {
    return (
      <div className="text-sm text-muted-foreground py-12 text-center">
        {t('history.no_data')}
      </div>
    )
  }

  const data = counts.map((value, i) => ({
    name: t(`history.stat.rank${i + 1}`),
    value,
    pct: ((value / total) * 100).toFixed(1),
  }))

  return (
    <div className="h-64 w-full">
      <ResponsiveContainer width="100%" height="100%">
        <PieChart>
          <Pie
            data={data}
            dataKey="value"
            nameKey="name"
            cx="50%"
            cy="50%"
            outerRadius="54%"
            innerRadius="30%"
            paddingAngle={2}
            labelLine={false}
            label={(props) => <RankLabel {...(props as unknown as LabelProps)} />}
          >
            {data.map((_, i) => (
              <Cell key={i} fill={COLORS[i % COLORS.length]} />
            ))}
          </Pie>
          <Tooltip
            contentStyle={{
              background: 'var(--color-popover)',
              border: '1px solid var(--color-border)',
              borderRadius: 8,
              color: 'var(--color-popover-foreground)',
            }}
            formatter={(value, name, ctx) => {
              const pct = (ctx as unknown as { payload?: { pct?: string } })
                ?.payload?.pct
              return [`${value} (${pct ?? '?'}%)`, String(name)]
            }}
          />
        </PieChart>
      </ResponsiveContainer>
    </div>
  )
}

type LabelProps = {
  cx: number
  cy: number
  midAngle: number
  outerRadius: number
  fill: string
  name?: string
  pct?: string
}

/** Close to its slice and small: the card is narrow in a small window, and
 *  the chart cuts off what does not fit. */
function RankLabel({ cx, cy, midAngle, outerRadius, fill, name = '', pct = '' }: LabelProps) {
  const angle = (-midAngle * Math.PI) / 180
  const x = cx + (outerRadius + 8) * Math.cos(angle)
  const y = cy + (outerRadius + 12) * Math.sin(angle)
  const side = Math.cos(angle)
  return (
    <text
      x={x}
      y={y}
      fill={fill}
      fontSize={12}
      textAnchor={Math.abs(side) < 0.2 ? 'middle' : side > 0 ? 'start' : 'end'}
      dominantBaseline="central"
    >
      {`${name} ${pct}%`}
    </text>
  )
}

import { Bar, BarChart, CartesianGrid, XAxis, YAxis } from "recharts"

import {
  ChartContainer,
  ChartLegend,
  ChartLegendContent,
  ChartTooltip,
  ChartTooltipContent,
  type ChartConfig,
} from "@/components/ui/chart"

export type RankedItem = { label: string; [key: string]: string | number | null }

type RankedBarsProps = { items: RankedItem[]; config: ChartConfig; format: (value: number) => string }

/** Horizontal bars per item (provider, tool, error kind), one bar per config key. */
export function RankedBars({ items, config, format }: RankedBarsProps) {
  const keys = Object.keys(config)
  // Rows of 28 px per bar keep labels readable at any count.
  const height = Math.max(120, items.length * keys.length * 18 + 64)
  return (
    <ChartContainer config={config} className="aspect-auto w-full" style={{ height }}>
      <BarChart data={items} layout="vertical" margin={{ top: 0, right: 12, bottom: 0, left: 0 }} barGap={2}>
        <CartesianGrid horizontal={false} strokeWidth={1} />
        <XAxis type="number" tickLine={false} axisLine={false} tickFormatter={format} />
        <YAxis
          type="category"
          dataKey="label"
          width={150}
          tickLine={false}
          axisLine={false}
          // Non-breaking spaces: recharts wraps tick text at spaces into lines that overlap.
          tickFormatter={(label: string) =>
            (label.length > 22 ? `${label.slice(0, 21)}…` : label).replaceAll(" ", "\u00a0")
          }
        />
        <ChartTooltip
          content={
            <ChartTooltipContent
              formatter={(value, name) => (
                <span className="flex w-full justify-between gap-3">
                  <span className="text-muted-foreground">{config[String(name)]?.label}</span>
                  <span className="font-mono font-medium tabular-nums">{format(Number(value))}</span>
                </span>
              )}
            />
          }
        />
        {keys.length > 1 && <ChartLegend content={<ChartLegendContent className="flex-wrap gap-x-4 gap-y-1" />} />}
        {keys.map((key) => (
          <Bar
            key={key}
            dataKey={key}
            fill={`var(--color-${key})`}
            radius={[0, 4, 4, 0]}
            maxBarSize={16}
            isAnimationActive={false}
          />
        ))}
      </BarChart>
    </ChartContainer>
  )
}

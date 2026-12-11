import { useTranslation } from "react-i18next"
import { Area, AreaChart, Bar, BarChart, CartesianGrid, Line, LineChart, XAxis, YAxis } from "recharts"

import {
  ChartContainer,
  ChartLegend,
  ChartLegendContent,
  ChartTooltip,
  ChartTooltipContent,
  type ChartConfig,
} from "@/components/ui/chart"
import type { MetricsWindow } from "@/features/metrics/api/metrics-schema"
import { clock } from "@/features/metrics/lib/format"
import { trimLeading, type Row } from "@/features/metrics/lib/rows"

type TimeChartProps = {
  rows: Row[]
  config: ChartConfig
  /** Stacked areas for shares of a whole, lines for percentiles, stacked bars for a breakdown per bucket. */
  form: "area" | "line" | "bar"
  window: MetricsWindow
  format: (value: number) => string
}

const MARGIN = { top: 4, right: 8, bottom: 0, left: 0 }

/**
 * One chart over time. Animation is off: points arrive every second and an
 * animated redraw would make the lines swim instead of grow.
 */
export function TimeChart({ rows, config, form, window, format }: TimeChartProps) {
  const { i18n } = useTranslation()
  const keys = Object.keys(config)
  const data = trimLeading(rows, keys)
  const tick = (t: number) => clock(t, i18n.language, window === "15m")
  const axes = (
    <>
      <CartesianGrid vertical={false} strokeWidth={1} />
      <XAxis
        dataKey="t"
        type="number"
        scale="time"
        domain={["dataMin", "dataMax"]}
        tickFormatter={tick}
        tickLine={false}
        axisLine={false}
        minTickGap={48}
      />
      <YAxis width={56} tickLine={false} axisLine={false} tickFormatter={format} />
      <ChartTooltip
        content={
          <ChartTooltipContent
            labelFormatter={(_, payload) => tick(Number(payload?.[0]?.payload?.t ?? 0))}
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
    </>
  )
  return (
    <ChartContainer config={config} className="aspect-auto h-56 w-full">
      {form === "area" ? (
        <AreaChart data={data} margin={MARGIN}>
          {axes}
          {keys.map((key) => (
            <Area
              key={key}
              dataKey={key}
              stackId="a"
              type="monotone"
              stroke={`var(--color-${key})`}
              fill={`var(--color-${key})`}
              fillOpacity={0.25}
              strokeWidth={2}
              isAnimationActive={false}
              connectNulls
            />
          ))}
        </AreaChart>
      ) : form === "line" ? (
        <LineChart data={data} margin={MARGIN}>
          {axes}
          {keys.map((key) => (
            <Line
              key={key}
              dataKey={key}
              type="monotone"
              stroke={`var(--color-${key})`}
              strokeWidth={2}
              dot={false}
              isAnimationActive={false}
              connectNulls
            />
          ))}
        </LineChart>
      ) : (
        <BarChart data={data} margin={MARGIN} barCategoryGap={2}>
          {axes}
          {keys.map((key, index) => (
            <Bar
              key={key}
              dataKey={key}
              stackId="a"
              fill={`var(--color-${key})`}
              stroke="var(--card)"
              strokeWidth={1}
              radius={index === keys.length - 1 ? [4, 4, 0, 0] : 0}
              maxBarSize={24}
              isAnimationActive={false}
            />
          ))}
        </BarChart>
      )}
    </ChartContainer>
  )
}

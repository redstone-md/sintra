import { useState } from "react"
import { useTranslation } from "react-i18next"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Badge } from "@/components/ui/badge"
import { Tabs, TabsList, TabsTrigger } from "@/components/ui/tabs"
import { WINDOWS, type MetricsWindow } from "@/features/metrics/api/metrics-schema"
import { ErrorsChart, ProvidersChart, ToolsChart } from "@/features/metrics/charts/breakdown-charts"
import { StageLatencyChart, VoiceDelayChart, WaitPathChart } from "@/features/metrics/charts/latency-charts"
import { CpuChart, MemoryChart } from "@/features/metrics/charts/load-charts"
import { SpeechBusyChart, WaitingChart } from "@/features/metrics/charts/time-charts"
import { EventLog } from "@/features/metrics/live/event-log"
import { NowPanel } from "@/features/metrics/live/now-panel"
import { TopConsumers } from "@/features/metrics/live/top-consumers"
import { Waterfall } from "@/features/metrics/live/waterfall"
import type { FeedStatus } from "@/features/metrics/lib/feed"
import { useMetrics } from "@/features/metrics/lib/use-metrics"
import { BentoGrid, BentoTile } from "@/shared/ui/bento-grid"
import { Page, PageHeader } from "@/shared/ui/page"
import { StatusDot, type Tone } from "@/shared/ui/status-dot"

const TONE: Record<FeedStatus, Tone> = {
  connecting: "pending",
  live: "live",
  paused: "muted",
  offline: "warning",
  disabled: "muted",
}

function Section({ title, children }: { title: string; children: React.ReactNode }) {
  return (
    <section className="flex flex-col gap-3">
      <h2 className="text-lg font-semibold tracking-tight">{title}</h2>
      {children}
    </section>
  )
}

/** Live load, latency and activity, streamed from the gateway. */
export function MonitoringPage() {
  const { t } = useTranslation()
  const [window, setWindow] = useState<MetricsWindow>("15m")
  const feed = useMetrics(window)
  return (
    <Page>
      <PageHeader
        title={t("nav.monitoring")}
        description={t("pages.monitoring")}
        actions={
          <>
            <Badge variant="outline" className="gap-1.5">
              <StatusDot tone={TONE[feed.status]} />
              {t(`metrics.status.${feed.status}`)}
            </Badge>
            <Tabs value={window} onValueChange={(value) => setWindow(value as MetricsWindow)}>
              <TabsList aria-label={t("metrics.window.label")}>
                {WINDOWS.map((w) => (
                  <TabsTrigger key={w} value={w}>
                    {t(`metrics.window.${w}`)}
                  </TabsTrigger>
                ))}
              </TabsList>
            </Tabs>
          </>
        }
      />
      {feed.status === "disabled" ? (
        <Alert>
          <AlertDescription>{t("metrics.disabled")}</AlertDescription>
        </Alert>
      ) : (
        <>
          <Section title={t("metrics.sections.now")}>
            <BentoGrid columns={3}>
              <BentoTile>
                <NowPanel feed={feed} />
              </BentoTile>
              <BentoTile>
                <TopConsumers feed={feed} />
              </BentoTile>
              <BentoTile>
                <EventLog feed={feed} />
              </BentoTile>
            </BentoGrid>
          </Section>
          <Section title={t("metrics.sections.load")}>
            <BentoGrid columns={4}>
              <BentoTile size="wide">
                <CpuChart feed={feed} />
              </BentoTile>
              <BentoTile size="wide">
                <MemoryChart feed={feed} />
              </BentoTile>
            </BentoGrid>
          </Section>
          <Section title={t("metrics.sections.latency")}>
            <BentoGrid columns={4}>
              <BentoTile size="wide">
                <VoiceDelayChart feed={feed} />
              </BentoTile>
              <BentoTile size="wide">
                <StageLatencyChart feed={feed} />
              </BentoTile>
              <BentoTile size="wide">
                <ProvidersChart feed={feed} />
              </BentoTile>
              <BentoTile size="wide">
                <ToolsChart feed={feed} />
              </BentoTile>
            </BentoGrid>
          </Section>
          <Section title={t("metrics.sections.time")}>
            <BentoGrid columns={4}>
              <BentoTile size="wide">
                <WaitPathChart feed={feed} />
              </BentoTile>
              <BentoTile size="wide">
                <WaitingChart feed={feed} />
              </BentoTile>
              <BentoTile size="wide">
                <SpeechBusyChart feed={feed} />
              </BentoTile>
              <BentoTile size="wide">
                <ErrorsChart feed={feed} />
              </BentoTile>
            </BentoGrid>
          </Section>
          <Waterfall feed={feed} />
        </>
      )}
    </Page>
  )
}

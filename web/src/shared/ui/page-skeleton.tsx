import { useTranslation } from "react-i18next"

import { Skeleton } from "@/components/ui/skeleton"

type PageSkeletonProps = {
  /** Small tiles above the body, as on the overview. */
  tiles?: number
  /** Height classes of the blocks below them. */
  blocks?: string[]
}

/** Placeholder in the shape of the page while its data loads. */
export function PageSkeleton({ tiles = 0, blocks = ["h-64"] }: PageSkeletonProps) {
  const { t } = useTranslation()
  return (
    <div className="flex flex-col gap-4" aria-busy="true" aria-label={t("common.loading")}>
      {tiles > 0 && (
        <div className="grid gap-4 sm:grid-cols-2 xl:grid-cols-4">
          {Array.from({ length: tiles }, (_, i) => (
            <Skeleton key={i} className="h-32 rounded-xl" />
          ))}
        </div>
      )}
      {blocks.map((height, i) => (
        <Skeleton key={i} className={`${height} rounded-xl`} />
      ))}
    </div>
  )
}

import { Skeleton } from "@/components/ui/skeleton"
import type { CategoryProps } from "@/features/settings/categories"
import { NvidiaKeyCard, RecognitionCard } from "@/features/settings/recognition/recognition-cards"
import { useRecognition } from "@/features/settings/recognition/use-recognition"
import { ProfileCard } from "@/features/settings/sections/system-cards"
import { useVoiceDraft } from "@/features/settings/voices/use-voice-draft"
import { ErrorNote, VoiceDefaultsCard, VoiceLibraryCard } from "@/features/settings/voices/voices-cards"
import { LoadError } from "@/shared/ui/load-error"
import { MasonryGrid } from "@/shared/ui/masonry-grid"

/**
 * The speech engine: hardware profile, voices and recognition. Voices and
 * recognition save through their own endpoints, so their cards carry a Save button.
 */
export function SpeechCategory({ settings: { draft, update } }: CategoryProps) {
  const voices = useVoiceDraft()
  const recognition = useRecognition()
  const voicesLoading = !voices.voices && !voices.error
  return (
    <div className="flex flex-col gap-4">
      <MasonryGrid>
        <ProfileCard profile={draft.profile} onChange={(profile) => update({ profile })} />
        {voicesLoading && <Skeleton className="h-72 rounded-xl" aria-busy="true" />}
        {!voices.voices && voices.error && <ErrorNote message={voices.error} />}
        <VoiceDefaultsCard state={voices} />
        {!recognition.saved &&
          (recognition.error ? (
            <LoadError error={recognition.error} onRetry={recognition.reload} />
          ) : (
            <Skeleton className="h-96 rounded-xl" aria-busy="true" />
          ))}
        <RecognitionCard state={recognition} />
        <NvidiaKeyCard state={recognition} />
      </MasonryGrid>
      <VoiceLibraryCard state={voices} />
    </div>
  )
}

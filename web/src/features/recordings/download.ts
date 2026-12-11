import type { RecordingsClient } from "@/shared/api/recordings-client"
import type { Recording } from "@/shared/api/recordings-schema"

/** Saves one layer (or the mix) as an .ogg file named after the room and layer. */
export async function download(client: RecordingsClient, recording: Recording, layer: string): Promise<void> {
  const blob = await client.audio(recording.id, layer, true)
  const url = URL.createObjectURL(blob)
  const link = document.createElement("a")
  link.href = url
  link.download = `${recording.room.name || "recording"}-${recording.started_at.slice(0, 10)}-${layer}.ogg`
  link.click()
  // The click starts the download synchronously; the URL is no longer needed after it.
  setTimeout(() => URL.revokeObjectURL(url), 0)
}

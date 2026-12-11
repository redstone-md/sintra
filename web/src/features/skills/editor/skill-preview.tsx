import { Markdown } from "@/components/ui/markdown"

/** Rendered instructions; loaded on demand because Markdown brings the code highlighter. */
export default function SkillPreview({ body }: { body: string }) {
  return <Markdown className="prose prose-sm max-w-none dark:prose-invert">{body}</Markdown>
}

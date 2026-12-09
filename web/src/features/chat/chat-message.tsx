import { useTranslation } from "react-i18next"

import { Message, MessageContent } from "@/components/ui/message"
import { ToolSteps } from "@/features/chat/tool-steps"
import type { ChatEntry } from "@/features/chat/use-chat"
import type { ChatReply } from "@/shared/api/agent-schema"
import { formatDuration } from "@/shared/lib/format"

export function ChatMessage({ entry }: { entry: ChatEntry }) {
  if (entry.role === "user") {
    return (
      <Message className="justify-end">
        <MessageContent className="bg-primary text-primary-foreground max-w-[85%] rounded-2xl px-4 py-2 whitespace-pre-wrap sm:max-w-[75%]">
          {entry.text}
        </MessageContent>
      </Message>
    )
  }
  const { reply } = entry
  return (
    <Message className="justify-start">
      <div className="flex max-w-full min-w-0 flex-col gap-1 sm:max-w-[85%]">
        <ToolSteps steps={reply.steps} />
        <MessageContent markdown className="bg-muted prose-sm dark:prose-invert max-w-none rounded-2xl px-4 py-2">
          {reply.reply}
        </MessageContent>
        <ReplyMeta reply={reply} />
      </div>
    </Message>
  )
}

function ReplyMeta({ reply }: { reply: ChatReply }) {
  const { t, i18n } = useTranslation()
  const number = new Intl.NumberFormat(i18n.language)
  const parts = [
    reply.provider,
    reply.model,
    reply.usage &&
      t("chat.tokens", {
        input: number.format(reply.usage.input_tokens),
        output: number.format(reply.usage.output_tokens),
      }),
    formatDuration(reply.elapsed_ms, i18n.language),
  ].filter(Boolean)
  return <p className="text-muted-foreground truncate px-1 font-mono text-xs">{parts.join(" · ")}</p>
}

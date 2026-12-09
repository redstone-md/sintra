import { useState } from "react"
import { useTranslation } from "react-i18next"
import { ArrowUpIcon, BotMessageSquareIcon, SquarePenIcon } from "lucide-react"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { ChatContainerContent, ChatContainerRoot, ChatContainerScrollAnchor } from "@/components/ui/chat-container"
import { Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from "@/components/ui/empty"
import { Loader } from "@/components/ui/loader"
import { Message } from "@/components/ui/message"
import { PromptInput, PromptInputAction, PromptInputActions, PromptInputTextarea } from "@/components/ui/prompt-input"
import { ChatMessage } from "@/features/chat/chat-message"
import { useChat } from "@/features/chat/use-chat"

const SUGGESTIONS = ["Который час?", "Что ты умеешь?", "What time is it in Tokyo?"]

export function ChatPage() {
  const { t } = useTranslation()
  const { entries, pending, error, send, reset } = useChat()
  const [draft, setDraft] = useState("")

  const submit = (text = draft) => {
    if (!text.trim() || pending) return
    setDraft("")
    void send(text)
  }

  return (
    // The header is a fixed height, so the chat fills the rest of the viewport
    // and only the message list scrolls.
    <div className="flex h-[calc(100svh-var(--header-height)-3rem)] min-h-0 flex-col gap-3 px-4 md:h-[calc(100svh-var(--header-height)-5rem)] lg:px-6">
      <div className="flex items-center justify-between gap-2">
        <p className="text-muted-foreground text-sm">{t("chat.hint")}</p>
        <Button variant="outline" size="sm" onClick={() => void reset()} disabled={entries.length === 0 && !error}>
          <SquarePenIcon />
          {t("chat.new")}
        </Button>
      </div>
      <ChatContainerRoot className="min-h-0 flex-1">
        <ChatContainerContent className="mx-auto w-full max-w-3xl gap-4 py-2">
          {entries.length === 0 && !pending ? (
            <Empty className="my-auto">
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <BotMessageSquareIcon />
                </EmptyMedia>
                <EmptyTitle>{t("chat.emptyTitle")}</EmptyTitle>
                <EmptyDescription>{t("chat.emptyText")}</EmptyDescription>
              </EmptyHeader>
              <EmptyContent className="flex-row flex-wrap justify-center">
                {SUGGESTIONS.map((s) => (
                  <Button key={s} variant="outline" size="sm" onClick={() => submit(s)}>
                    {s}
                  </Button>
                ))}
              </EmptyContent>
            </Empty>
          ) : (
            entries.map((entry) => <ChatMessage key={entry.id} entry={entry} />)
          )}
          {pending && (
            <Message className="justify-start px-1" aria-live="polite">
              <Loader variant="typing" />
            </Message>
          )}
          {error && (
            <Alert variant="destructive">
              <AlertDescription>{t("chat.failed", { message: error })}</AlertDescription>
            </Alert>
          )}
          <ChatContainerScrollAnchor />
        </ChatContainerContent>
      </ChatContainerRoot>
      <PromptInput
        value={draft}
        onValueChange={setDraft}
        onSubmit={() => submit()}
        isLoading={pending}
        className="mx-auto w-full max-w-3xl"
      >
        <PromptInputTextarea placeholder={t("chat.placeholder")} aria-label={t("chat.placeholder")} />
        <PromptInputActions className="justify-end pt-2 sm:justify-between">
          <span className="text-muted-foreground hidden px-2 text-xs sm:inline">{t("chat.keys")}</span>
          <PromptInputAction tooltip={t("chat.send")}>
            <Button size="icon-sm" className="rounded-full" disabled={!draft.trim() || pending} onClick={() => submit()} aria-label={t("chat.send")}>
              <ArrowUpIcon />
            </Button>
          </PromptInputAction>
        </PromptInputActions>
      </PromptInput>
    </div>
  )
}

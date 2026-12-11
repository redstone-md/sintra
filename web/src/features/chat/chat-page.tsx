import { useState } from "react"
import { useTranslation } from "react-i18next"
import { ArrowUpIcon, BotMessageSquareIcon, SquarePenIcon } from "lucide-react"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { ChatContainerContent, ChatContainerRoot, ChatContainerScrollAnchor } from "@/components/ui/chat-container"
import { Loader } from "@/components/ui/loader"
import { Message } from "@/components/ui/message"
import { PromptInput, PromptInputAction, PromptInputActions, PromptInputTextarea } from "@/components/ui/prompt-input"
import { ChatMessage } from "@/features/chat/chat-message"
import { useChat } from "@/features/chat/use-chat"
import { EmptyState } from "@/shared/ui/empty-state"
import { Page, PageHeader } from "@/shared/ui/page"

// Keys of the starter prompts in the chat strings; the text follows the dashboard language.
const SUGGESTIONS = ["time", "skills", "tokyo"] as const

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
    <Page fill className="h-[calc(100svh-var(--header-height))] gap-4 pb-4">
      <PageHeader
        title={t("nav.chat")}
        description={t("chat.hint")}
        actions={
          <Button variant="outline" size="sm" onClick={() => void reset()} disabled={entries.length === 0 && !error}>
            <SquarePenIcon />
            {t("chat.new")}
          </Button>
        }
      />
      <ChatContainerRoot className="min-h-0 flex-1">
        <ChatContainerContent className="mx-auto w-full max-w-3xl gap-4 py-2">
          {entries.length === 0 && !pending ? (
            <EmptyState
              className="my-auto"
              icon={BotMessageSquareIcon}
              title={t("chat.emptyTitle")}
              description={t("chat.emptyText")}
              action={
                <div className="flex flex-wrap justify-center gap-2">
                  {SUGGESTIONS.map((key) => {
                    const text = t(`chat.suggestions.${key}`)
                    return (
                      <Button key={key} variant="outline" size="sm" className="rounded-full" onClick={() => submit(text)}>
                        {text}
                      </Button>
                    )
                  })}
                </div>
              }
            />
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
        className="mx-auto w-full max-w-3xl shadow-xs"
      >
        <PromptInputTextarea placeholder={t("chat.placeholder")} aria-label={t("chat.placeholder")} />
        <PromptInputActions className="justify-end pt-2 sm:justify-between">
          <span className="text-muted-foreground hidden px-2 text-xs sm:inline">{t("chat.keys")}</span>
          <PromptInputAction tooltip={t("chat.send")}>
            <Button
              size="icon-sm"
              className="rounded-full"
              disabled={!draft.trim() || pending}
              onClick={() => submit()}
              aria-label={t("chat.send")}
            >
              <ArrowUpIcon />
            </Button>
          </PromptInputAction>
        </PromptInputActions>
      </PromptInput>
    </Page>
  )
}

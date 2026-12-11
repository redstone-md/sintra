import { useState } from "react"
import { useTranslation } from "react-i18next"
import { ArrowUpIcon, BotMessageSquareIcon, SparklesIcon, SquarePenIcon } from "lucide-react"

import { Alert, AlertDescription } from "@/components/ui/alert"
import { Button } from "@/components/ui/button"
import { ChatContainerContent, ChatContainerRoot, ChatContainerScrollAnchor } from "@/components/ui/chat-container"
import { Loader } from "@/components/ui/loader"
import { Message } from "@/components/ui/message"
import { PromptSuggestion } from "@/components/ui/prompt-suggestion"
import { PromptInput, PromptInputAction, PromptInputActions, PromptInputTextarea } from "@/components/ui/prompt-input"
import { ChatMessage } from "@/features/chat/chat-message"
import { SessionRail } from "@/features/chat/session-rail"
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
    <Page fill className="h-[calc(100svh-var(--header-height))] gap-4 pb-4 md:h-[calc(100svh-var(--header-height)-1rem)]">
      <PageHeader
        icon={BotMessageSquareIcon}
        title={t("nav.chat")}
        description={t("chat.hint")}
        actions={
          <Button variant="outline" size="sm" onClick={() => void reset()} disabled={entries.length === 0 && !error}>
            <SquarePenIcon />
            {t("chat.new")}
          </Button>
        }
      />
      <div className="grid min-h-0 flex-1 gap-4 xl:grid-cols-[minmax(0,1fr)_18rem]">
        <section className="flex min-h-0 flex-col gap-4 rounded-xl border bg-card/40 p-2 sm:p-3" aria-label={t("nav.chat")}>
          <ChatContainerRoot className="min-h-0 flex-1">
            <ChatContainerContent className="mx-auto w-full max-w-3xl gap-4 py-2">
              {entries.length === 0 && !pending ? (
                <EmptyState
                  className="my-auto"
                  icon={SparklesIcon}
                  title={t("chat.emptyTitle")}
                  description={t("chat.emptyText")}
                  action={
                    <div className="flex flex-wrap justify-center gap-2">
                      {SUGGESTIONS.map((key) => {
                        const text = t(`chat.suggestions.${key}`)
                        return (
                          <PromptSuggestion key={key} size="sm" onClick={() => submit(text)}>
                            {text}
                          </PromptSuggestion>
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
            className="mx-auto w-full max-w-3xl bg-background shadow-sm"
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
        </section>
        <aside className="hidden flex-col gap-4 xl:flex">
          <SessionRail entries={entries} />
        </aside>
      </div>
    </Page>
  )
}

import { useRef, useState } from "react"
import { useTranslation } from "react-i18next"
import { FolderOpenIcon, UploadIcon } from "lucide-react"

import { Button } from "@/components/ui/button"
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card"
import { Field, FieldError, FieldGroup, FieldLabel } from "@/components/ui/field"
import { Input } from "@/components/ui/input"
import { InputGroup, InputGroupAddon, InputGroupButton, InputGroupInput } from "@/components/ui/input-group"
import { Spinner } from "@/components/ui/spinner"
import { useClient } from "@/features/auth/session-context"
import { errorText, notifySuccess } from "@/shared/lib/notify"

const ACCEPT = ".mp3,.ogg,.oga,.opus,.wav,.flac,.m4a,audio/*"

/** Add a sound from a file on this computer. */
export function UploadCard({ onUploaded }: { onUploaded: () => void }) {
  const { t } = useTranslation()
  const client = useClient()
  const input = useRef<HTMLInputElement>(null)
  const [name, setName] = useState("")
  const [file, setFile] = useState<File | null>(null)
  const [busy, setBusy] = useState(false)
  const [error, setError] = useState<string | null>(null)

  const upload = async (chosen: File) => {
    setBusy(true)
    setError(null)
    try {
      const sound = await client.uploadSound(name.trim(), chosen)
      notifySuccess(t("soundpad.upload.uploaded", { name: sound.name }))
      setName("")
      setFile(null)
      if (input.current) input.current.value = ""
      onUploaded()
    } catch (e) {
      setError(errorText(e))
    } finally {
      setBusy(false)
    }
  }

  return (
    <Card>
      <CardHeader>
        <CardTitle>{t("soundpad.upload.title")}</CardTitle>
        <CardDescription>{t("soundpad.upload.hint")}</CardDescription>
      </CardHeader>
      <CardContent>
        <form
          onSubmit={(e) => {
            e.preventDefault()
            if (file && name.trim()) void upload(file)
          }}
        >
          <FieldGroup>
            <Field>
              <FieldLabel htmlFor="upload-file">{t("soundpad.upload.file")}</FieldLabel>
              {/* The native input stays hidden: its button and "no file" text follow the browser language, not the dashboard's. */}
              <input
                ref={input}
                type="file"
                accept={ACCEPT}
                hidden
                onChange={(e) => {
                  const chosen = e.target.files?.[0] ?? null
                  setFile(chosen)
                  if (chosen && !name.trim()) setName(chosen.name.replace(/\.[^.]+$/, ""))
                }}
              />
              <InputGroup>
                <InputGroupInput
                  id="upload-file"
                  readOnly
                  className="cursor-pointer truncate"
                  value={file?.name ?? ""}
                  title={file?.name}
                  placeholder={t("soundpad.upload.noFile")}
                  onClick={() => input.current?.click()}
                />
                <InputGroupAddon align="inline-end">
                  <InputGroupButton variant="secondary" onClick={() => input.current?.click()}>
                    <FolderOpenIcon />
                    {t("soundpad.upload.choose")}
                  </InputGroupButton>
                </InputGroupAddon>
              </InputGroup>
            </Field>
            <Field data-invalid={error ? true : undefined}>
              <FieldLabel htmlFor="upload-name">{t("soundpad.upload.name")}</FieldLabel>
              <Input id="upload-name" value={name} onChange={(e) => setName(e.target.value)} />
              {error && <FieldError>{error}</FieldError>}
            </Field>
            <Button type="submit" variant="outline" disabled={!file || !name.trim() || busy}>
              {busy ? <Spinner /> : <UploadIcon />}
              {t("soundpad.upload.submit")}
            </Button>
          </FieldGroup>
        </form>
      </CardContent>
    </Card>
  )
}

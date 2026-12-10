import { toast } from "sonner"

import i18n from "@/shared/i18n"

export function errorText(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}

/** A short confirmation that an action reached the gateway. */
export function notifySuccess(message: string): void {
  toast.success(message)
}

/** A failed action that has no form field to show the error next to. */
export function notifyError(error: unknown, title = i18n.t("toast.failed")): void {
  toast.error(title, { description: errorText(error) })
}

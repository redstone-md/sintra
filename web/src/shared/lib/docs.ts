const DOCS_BASE = "https://github.com/redstone-md/sintra/blob/main/docs"

/** The documentation folder on GitHub. */
export const DOCS_URL = "https://github.com/redstone-md/sintra/tree/main/docs"

/** A page of the documentation, optionally at a heading anchor. */
export function docsPage(page: string, anchor?: string): string {
  return `${DOCS_BASE}/${page}${anchor ? `#${anchor}` : ""}`
}

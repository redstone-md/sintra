/** Two letters for an avatar: initials of the name, or the start of the id. */
export function initials(person: { id: string; name?: string | null }): string {
  const words = (person.name ?? person.id).split(/[\s._-]+/).filter(Boolean)
  return (words.length > 1 ? words[0][0] + words[1][0] : (words[0] ?? "?").slice(0, 2)).toUpperCase()
}

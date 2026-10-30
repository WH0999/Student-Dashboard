const scheduleDateFormatter = new Intl.DateTimeFormat('de-DE', {
  timeZone: 'Europe/Berlin',
  year: 'numeric',
  month: '2-digit',
  day: '2-digit'
})

export function getScheduleDate(timestamp: number): string {
  const parts: Record<string, string> = {}
  for (const part of scheduleDateFormatter.formatToParts(timestamp)) {
    parts[part.type] = part.value
  }

  return `${parts.year}-${parts.month}-${parts.day}`
}

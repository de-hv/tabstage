
/** The ticket id shown before a name, such as `PROJ-123`. */
export function TicketChip({ ticketId }: { ticketId?: string }) {
  if (!ticketId) return null;
  return (
    <span className="ticket" title={`Ticket ${ticketId}`}>
      {ticketId}
    </span>
  );
}

/** A name with its ticket in front, for accessible labels. */
export function withTicket(name: string, ticketId?: string): string {
  return ticketId ? `${ticketId} ${name}` : name;
}

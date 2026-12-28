// Screens load in steps (a call, then another with its answer), and a person can ask again before an answer arrives:
// clicks a second narrator, types one more letter. Commands run side by side off the main thread, so answers come back
// in any order. A loader takes a ticket when it starts and writes an answer only while its ticket is the latest.

/** A ticket: whether the request that took it is still the latest one. */
export type Ticket = () => boolean;

/** The tickets of one loader: each new one makes every earlier one stale; `peek` gives the latest without a new one
 * (for a step that belongs to the request already running, such as the next page of its list). */
export interface Tickets {
  (): Ticket;
  peek: () => Ticket;
}

export function latest(): Tickets {
  let last = 0;
  const ticket = (mine: number): Ticket => () => mine === last;
  return Object.assign(() => ticket(++last), { peek: () => ticket(last) });
}

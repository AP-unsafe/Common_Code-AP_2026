Main requests, translated from Italian.

1. Another group reported that a ship with a `ShipRound` field cannot be moved
   into a thread, because the field is not `Send`. Check whether the report is
   founded, find the possible solutions and say which changes are ours and which
   belong to the users.

2. Which fix do you recommend, and why? Is it enough to build the ship inside its
   thread? Can the fix cause other problems?

3. Do we have to ask another group to add `Send` to `ShipTrait`?
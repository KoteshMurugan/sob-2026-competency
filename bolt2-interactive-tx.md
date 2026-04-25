# BOLT 2 — Interactive Transaction Construction State Machine

This is a short description of the interactive transaction (interactive-tx) construction protocol from BOLT 2, as used by dual-funded channel opens (`open_channel2` / `accept_channel2`) and by RBF of the funding transaction.

The interactive-tx subprotocol is the part of BOLT 2 where two peers cooperatively build a single Bitcoin transaction, alternating turns to add or remove inputs and outputs until both sides agree they are done.

## Roles and serial IDs

- The **opener** is the peer that initiated the channel via `open_channel2`.
- The **accepter** is the peer that responded with `accept_channel2`.
- Every input and output added during the negotiation carries a 64-bit **`serial_id`**.
- The **least significant bit** of `serial_id` encodes the role:
  - `serial_id & 1 == 0` → contributed by the **opener**.
  - `serial_id & 1 == 1` → contributed by the **accepter**.
- A peer must not add an input or output with a `serial_id` whose parity belongs to the other side, and must not remove an input or output it did not itself contribute.
- Serial IDs must be unique within the negotiation.

This parity rule is enforced very early in the receive path of real implementations (for example in CLN's `dualopend`), which is why a fuzzer that does not respect it gets rejected before reaching the deeper PSBT-handling code.

## Setup

1. Opener sends `open_channel2`, including channel parameters, fee rate, locktime, and required confirmation depth.
2. Accepter responds with `accept_channel2`, including its own contribution intent and parameters.

Once `accept_channel2` has been received, both peers have agreed on channel parameters and the interactive negotiation begins. The opener moves first.

## Negotiation messages and turn taking

During negotiation, the peers alternate strictly: each peer sends exactly one message and then waits for the other peer's reply. The allowed messages are:

- **`tx_add_input`** — adds an input to the shared transaction. Carries a `serial_id`, the previous transaction (so the receiver can validate the prevout), the output index being spent, and a sequence number. Inputs must be confirmed segwit outputs.
- **`tx_add_output`** — adds an output to the shared transaction. Carries a `serial_id`, an amount in satoshis, and a `scriptPubKey`.
- **`tx_remove_input`** — removes an input previously added by *this* peer, identified by `serial_id`.
- **`tx_remove_output`** — removes an output previously added by *this* peer, identified by `serial_id`.
- **`tx_complete`** — signals that this peer has nothing further to add or remove.

Per-peer limits and validity rules apply throughout: caps on the number of inputs and outputs each side may contribute, dust-limit checks on outputs, the requirement that the funding output be present in the final transaction, and the requirement that the sum of inputs covers the sum of outputs plus the negotiated fees.

## Termination

There are three terminal states.

1. **Success — mutual `tx_complete`.** Negotiation ends when both peers have sent `tx_complete` *consecutively*, with no intervening `tx_add_*` or `tx_remove_*` from either side. At that point the shared transaction is finalized. Both peers compute the same funding `txid` and channel id (BOLT 2 v2 derives the channel id from the funding outpoint), exchange `commitment_signed`, and then exchange `tx_signatures` to broadcast the funding transaction.

2. **Abort — `tx_abort`.** Either peer may send `tx_abort` at any time during negotiation. This ends the interactive-tx session immediately; the channel is not created and any provisional state is discarded. The peer receiving `tx_abort` should also reply with `tx_abort` so the protocol is symmetric.

3. **Disconnect or protocol error.** A protocol violation (wrong serial-id parity, duplicate `serial_id`, removing an input the peer did not add, exceeding the per-peer input/output caps, an invalid prevout, etc.) is treated as a fatal error and the connection is dropped. On reconnect, the negotiation does not resume — it must be started again.

## RBF restart

After a successful negotiation but before the funding transaction confirms, either peer may bump the fee:

- The initiator sends **`tx_init_rbf`** with a new (higher) fee rate.
- The other peer responds with **`tx_ack_rbf`** to accept (or rejects with `tx_abort`).
- A fresh interactive negotiation begins under the same rules as above. The previous proposed funding transaction is replaced once the new one reaches mutual `tx_complete` and both sides exchange `tx_signatures` again.

## Why this matters for fuzzing

The interactive-tx state machine is what makes dual funding an interesting fuzzing target rather than a single-message parser:

- Mutation has to respect role-based serial-id parity to make any progress at all.
- The "valid" state space is large because any sequence of `tx_add_*` and `tx_remove_*` is allowed up to the per-peer caps, and the same negotiation can be restarted via RBF.
- Bugs can hide not in the message decoder but in *combinations* of operations on the shared PSBT — for example, removing an input that another peer is implicitly relying on, or interleaving adds and removes near a `tx_complete` boundary.

A useful dual-funding fuzzer therefore needs a typed IR for these messages, a generator that respects parity and turn order, and seeds that already pass the early state-machine gates so mutation can reach the deeper PSBT handling code.

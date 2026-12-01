# Runbook 9: Lost Encryption Keys

| Field | Value |
|---|---|
| Title | Runbook 9: Lost Encryption Keys |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.25), [R15](../../../.kiro/specs/personal-media-ecosystem/requirements.md) (15.6, 15.7, 15.9), Appendix E scenario 9 |

Shared blocks CB-1 to CB-5 and the rules for RPO, RTO and rollback are in the [overview](./00-overview.md).

## 1. Trigger

The user can no longer open encrypted data, or reports the loss of key material: the unlock passphrase, the Recovery_Code, the only Device that can unlock the Vault, the platform secure store of a node (after a reset), or the key store itself. Also start this runbook when a key-recovery validation is FAILED.

This runbook does **not** promise recovery. The outcome depends on what is still held (key management, section 8.1).

Not this scenario: a Device was lost with keys on it (runbook 11), a node was lost and keys must be rotated (runbooks 2, 3 or 13).

## 2. Prerequisites

1. An inventory of what the user still holds: the Recovery_Code (on paper or in a password manager), the unlock passphrase, enrolled Devices that can unlock, and any node that still holds KB or KT.
2. Access to a copy of the key store: in a Backup_Repository, an off-site copy, or on a node (key management, section 5.3).
3. A clean environment that holds no key of the live system, for the key-recovery procedure.
4. The scope of encrypted data: Vault media, encrypted Backup_Repositories, encrypted off-site and cloud copies.

## 3. Ordered steps

1. **Run CB-1.** Freeze rotation, revocation of the last unlock path, and pruning of every repository and key-store copy. The Ecosystem refuses the command that removes the last unlock path without a validated Recovery_Code (A-K09). Do not override it.
2. **Classify the loss** by the table of key management, section 7.1, and take the matching path.

| Situation | What the user has | Path |
|---|---|---|
| A. Forgot the unlock passphrase | Recovery_Code | Step 3 |
| B. Lost the Recovery_Code | A working Device or an unlocked session | Step 4 |
| C. Lost every Device and node | Recovery_Code and a key-store copy | Step 5 |
| D. Lost a node's secure store | Recovery_Code or another recovery copy | Step 6 |
| E. Lost the key store on every copy | Recovery_Code, but no key store | Step 7 |
| F. Lost the Recovery_Code, the passphrase and every Device that can unlock | Nothing that opens the keys | Step 8 |

3. **Path A.** Open the recovery copy of KX with the recovery KEK from the Recovery_Code. Set a new passphrase and rewrap. Vault data is not changed. Go to step 9.
4. **Path B.** While a Device or session still works, generate a new KR and a new Recovery_Code, and have the user confirm it before any further encrypted write. The old copies of the key store stay readable under the old code until they expire, so say that. Mark key recovery STALE and go to step 9.
5. **Path C.** On a clean Device, enter the Recovery_Code. Locate the key-store copy in the repository or the off-site copy. Unwrap KX, KB and KT. Sample-decrypt a canary and real objects across the oldest and newest points (key management, section 7.2). Then restore by runbook 8 or 4, as the case requires. Time bound A-D07.
6. **Path D.** Rebuild the node's KB or KT from the recovery KEK. Enroll the node again if its identity was lost. No data is affected if the Recovery_Code is held.
7. **Path E.** The wrapped DEKs existed only in the lost key store. The objects they protect cannot be decrypted even with the Recovery_Code. Find any other key-store copy (every node, every repository, every off-site copy). If none exists, classify the affected objects as unrecoverable and continue as path F for those objects only.
8. **Path F.** Tell the user the facts of the disclosure that was confirmed before encryption was enabled. Vault media and every encrypted backup, off-site copy and encrypted-target copy cannot be opened, by anyone. Normal and Hidden content that remains in readable form on the user's own Hub and Replica nodes is not affected (key management, section 8.1). **Do not** attempt to break the encryption, accept escrow from a third party, or report the data as protected. List the affected objects as **unrecoverable**. They do not count toward any Replica or backup count (INV-025). Offer these actions:
   - Keep the encrypted copies, in case a code is found later.
   - Create a new key hierarchy and re-protect the readable library with a new encrypted backup. The new Recovery_Code is confirmed before the first encrypted write.
   - Re-ingest the Vault from any readable source the user still has, for example a Device that holds plaintext.
9. **Re-validate.** Run the key-recovery validation procedure with the real Recovery_Code (key management, section 7.2). Without the real code, it is not a validation. Update the state of the key recovery of each repository.
10. **Run CB-4.** Report the data validation and the key-recovery validation separately. A Vault backup is shown as proven recoverable only when both hold.

## 4. Validation steps

| # | Check | Pass condition |
|---|---|---|
| 1 | Key recovery state | VALIDATED for the current key-store version, or reported as STALE, FAILED or NEVER_RUN with the reason. |
| 2 | Decryption | A canary object and a sample of real Vault and backup objects decrypt and their plaintext checksums match. |
| 3 | Recovery_Code | The user holds a code that passes the checksum and the verifier. |
| 4 | Unlock paths | At least two independent unlock paths exist, or the user is warned that only one exists. |
| 5 | Reporting | Unrecoverable objects are listed and are not in any protected count. |
| 6 | Backups | Each encrypted repository is reported as recoverable only if its key recovery is VALIDATED. |

## 5. Expected RPO and RTO (Assumptions)

| Case | Standard RPO / RTO | Important RPO / RTO | Critical RPO / RTO | Label |
|---|---|---|---|---|
| A to D: the Recovery_Code or an unlock path is held | RPO 0. RTO: key recovery within 4 hours, then restore by the runbook that applies | Same | Same | A-D07 |
| E: a key-store copy survives somewhere | RPO 0 for objects whose wrapped DEK survived | Same | Same | Key management, section 5.3 |
| E: no key-store copy | **No recovery** of the affected encrypted objects | Same | Same | Key management, section 8.1 |
| F: nothing opens the keys | **No recovery.** RPO is total for Vault and encrypted backups. No RTO is defined | Same | Same | Key management, sections 8.1 and 8.4 |

No time is stated for the no-recovery cases. The tier RPO and RTO do not apply to data that cannot be decrypted.

Topology effect: the topology decides how much encrypted data exists. Topologies A to C hold Normal and Hidden content readable on the user's nodes, and may hold encrypted Vault data. Topologies D to F add an encrypted repository and encrypted off-site copies, which are the content at risk in path F.

## 6. Rollback

- **A new passphrase** can be changed again. **A new Recovery_Code** replaces the old one. Rotation is not undone, and a rotation of KR or a master key sets key recovery to STALE until the next validation passes.
- **Re-protection of the readable library** is additive. The old encrypted copies are kept and not deleted.
- **A lost key cannot be recovered by rollback.** The safe stopping point is the report that lists the unrecoverable objects, with the encrypted copies kept.

## 7. Related documents and residual risk

- [Key management](../../08-security/key-management.md), [node trust](../../08-security/node-trust.md), [Device identity](../../08-security/device-identity.md).
- **Residual risk.** The loss of the Recovery_Code, the passphrase and every unlocking Device is permanent for the encrypted data. The Ecosystem keeps no escrow and offers no reset that keeps the data (key management, section 8.4). Reminders and drills reduce the chance, they do not remove it.

# Runbook 11: Lost or Stolen Device

| Field | Value |
|---|---|
| Title | Runbook 11: Lost or Stolen Device |
| Status | Draft |
| Version | 0.1.0 |
| Last updated | 2026-11-30 |
| Linked requirements | [R12](../../../.kiro/specs/personal-media-ecosystem/requirements.md) (12.25), [R15](../../../.kiro/specs/personal-media-ecosystem/requirements.md) (15.11), [R29](../../../.kiro/specs/personal-media-ecosystem/requirements.md) (29.1), Appendix E scenario 11 |

Shared blocks CB-1 to CB-5 and the rules for RPO, RTO and rollback are in the [overview](./00-overview.md).

## 1. Trigger

The user reports a Device (a phone, a tablet or a laptop that is a Device and not a node) lost, stolen or suspected of compromise. The Device may be offline and unreachable.

Not this scenario: a lost Storage_Node (runbooks 2, 3 or 13, with `RevokeNodeCommand`), a Device that works but whose owner retires it (use sign-out or revocation with reason "retired", [Device identity, section 6.8](../../08-security/device-identity.md)), or lost keys with no Device at all (runbook 9).

## 2. Prerequisites

1. The user has access to the Hub's local interface or to an administrator Device. A Device cannot revoke other Devices while it has no reachable Hub (Device identity, section 3.3).
2. The identity of the Device in the registry and its last session time.
3. Whether the Device held Vault keys (KX) or could unlock the Vault.
4. The Recovery_Code, if the Vault key must be rotated.

## 3. Ordered steps

1. **Revoke at once.** Run `RevokeDeviceCommand` with the Device and a reason (lost, stolen or suspected compromise). It needs only the authorization of the registry rules and is not refused by any Replica or tier rule. It takes effect at the Hub at commit: the credential and tokens are withdrawn, new sessions are refused (INV-010), open sessions end, and the Device is removed from synchronization and from placement (Device identity, section 6.2). The Hub does not wait to reach the Device. Time bound A-D05.
2. **Run CB-1 for this scope.** Freeze rotation of the last unlock path for the Vault until the plan of step 6 is clear. Note the time of the last confirmed operation of the Device.
3. **Check what was in flight.** Operations confirmed before the commit keep their result. Unconfirmed operations are not committed (Device identity, section 6.4). The Hub lists the items that exist only on the Device and have no Protection_Receipt. These are not protected by the Ecosystem, and the user is told which they are.
4. **Read the Vault exposure flag.** The revocation record sets the flag when the Device held KX or could unlock the Vault. If it is set, the user is told that revocation alone does not close the exposure, and what remains to do. If the flag is not set, say so.
5. **Propagate the revocation.** The new list version reaches every reachable node over the control channel (assumed within 60 seconds, A-L02). A node that missed it applies it at reconnection. A node disconnected longer than the credential validity refuses new Device sessions until it synchronizes (Device identity, section 6.3).
6. **Rotate keys.** Follow key management, section 6.3: rotate KX if the Device held it unlocked or could unlock it, with the user's confirmation and a held Recovery_Code. Offer DEK rotation for Vault objects that the Device could reach. Tell the user that rotation does not remove data already copied.
7. **Review recent activity.** Read the audit record of the Device's requests for the period before the report. If the user suspects bad writes from a compromised Device, use the normal version history and the restore paths for the affected assets (runbook 6 for deleted or changed assets).
8. **Replace the Device.** Pair a new Device by the pairing ceremony with the fingerprint compared out of band (Device identity, section 4). The new Device gets new keys. Content already in the Catalog is not uploaded twice, because operation identifiers and checksums deduplicate it (INV-006).
9. **If the Device is found,** it pairs again as a new Device. The old identity stays Revoked, because its key may have been copied (Device identity, section 6.9).
10. **Run CB-4** for the report: the time of revocation, the exposure flag, the items not protected, the keys rotated and the new Device.

## 4. Validation steps

| # | Check | Pass condition |
|---|---|---|
| 1 | Registry | The Device is Revoked and its fingerprint is on the list with the new list version. |
| 2 | Session test | A request with the old credential, from a test client, is refused with reason "revoked". |
| 3 | Propagation | Every serving node holds the new list version, or is listed as not yet synchronized. |
| 4 | Exposure | The Vault exposure state is closed (rotation done) or reported as open with the reason. |
| 5 | Unprotected items | The user has the list of items that existed only on the Device. |
| 6 | New Device | It is paired, receives only its scopes, and no Vault key until the user unlocks. |
| 7 | Key recovery | After a rotation of KR or a master key the key recovery state is STALE until a drill passes. |

## 5. Expected RPO and RTO (Assumptions)

| Case | Standard RPO / RTO | Important RPO / RTO | Critical RPO / RTO | Label |
|---|---|---|---|---|
| Items already ingested with a Protection_Receipt | RPO 0 | RPO 0 | RPO 0 | The Hub holds them |
| Items on the Device without a Protection_Receipt | RPO: everything not yet ingested is lost if the Device is not recovered | Same | Same | INV-029, Device identity, section 6.4 |
| Revocation committed at the Hub | RTO 15 minutes from the report, when the Hub is reachable | Same | Same | A-D05 |
| Vault key rotation after exposure | Within 24 hours of the report (working target) | Same | Same | A-D07 gives the key-procedure time |
| Hub unreachable by the administrator | The revocation cannot be recorded. The Device is not excluded until the Hub is reached | Same | Same | Device identity, section 6.5 |

The tier RPO and RTO are not the measure here. The relevant measure is the revocation time and the set of items without a receipt.

Topology effect: topology A has one Device and no Hub, so no registry exists and there is nothing to revoke. The Device holds the library and its protection is the platform's file protection (node trust, section 6.5). Topologies B to F have a Hub and a registry, and differ only in how many nodes need the list. Topology F does not change the case.

## 6. Rollback

- **Revocation is not undone.** A revoked identity is never reactivated. A recovered Device enrolls as new.
- **Key rotation is not undone.**
- **A mistaken revocation** (the Device was only misplaced) is handled by pairing the same hardware again as a new Device. No data is lost, because content on the Hub is not changed by revocation (INV-014).
- **The safe stopping point** is after step 3. The Device is excluded and nothing else changed.

## 7. Related documents and residual risk

- [Device identity](../../08-security/device-identity.md), [key management](../../08-security/key-management.md), [node trust](../../08-security/node-trust.md), [Device synchronization and ingestion](../../05-synchronization/device-sync-and-ingestion.md).
- **Residual risk.** No remote wipe is promised. A lost, offline Device can still be used for what it already holds, under the platform's file protection, until Vault unlock expiry. Data already copied by a thief is not recalled by rotation.

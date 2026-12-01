# Handoff

Review the existing draft PR and GitHub job results. The product lifecycle job uses a higher test bundle version and installs the pinned Sprint 7 build first. Rollback is explicitly tested by removing the candidate and reinstalling the baseline. No migration is required for ShieldPlus service data.

The saved integrity baseline belongs to a Windows user profile. Its current hash and the last 16 approvals are protected with current-user DPAPI. The legacy session comparison becomes persistent after an explicit save. A Windows user able to write and re-protect their own stored data is outside the integrity boundary. Removal requires confirmation and removes the stored approvals.

Do not publish the local NSIS candidate as production. The signing key and independent security review are still release dependencies. Review a candidate's exact hashes before installing it in an isolated environment.

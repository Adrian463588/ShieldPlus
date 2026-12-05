# Alpha.8 local release evidence

The tested package sources match the runtime files on `287e60c24a898684b9af4410d5a92ba900fa7c3f`. The follow-up commit split the Windows test and updated evidence. Runtime and bundle inputs are identical.

| Local artifact | Bytes | Verified SHA-256 |
|---|---:|---|
| `ShieldPlus_0.1.0-alpha.8_x64-setup.exe` | 10,065,116 | `018a2f542b879a59d40b979d3893fa5147e8246f976712f1c70d2dd7cf4fdb5f` |
| `ShieldPlus_0.1.0-alpha.8_x64-portable.zip` | 15,075,679 | `1410284db9a57498ee9f8ed6802913af353589671fb5d96b57c3316b3e34d28a` |

`scripts/build-release.ps1` and `scripts/generate-sbom.mjs` exited 0 on Windows 11. The candidate is stored in the worktree's ignored build output. Both binaries and twelve resources in the portable archive matched their manifests. The parsed SPDX 2.3 inventory contained 672 package identifiers with no duplicates.

REA MCP inspected the candidate's static PE headers. The candidate desktop binary hash is `44e02bd49e3448984945a680149be63d5ca8d48993e5c1d60d924cbec0eb349b`. The x64 image retained the baseline ASLR, high-entropy VA and NX declarations. Header analysis gives no runtime or Authenticode validity guarantee.

Windows reported `NotSigned` for the NSIS setup. The candidate package lifecycle and an upgrade with the alpha.7 service actively holding its profile database remain open. The public installer and portable bundle remain at [alpha.7](https://github.com/Adrian463588/ShieldPlus/releases/tag/v0.1.0-alpha.7).

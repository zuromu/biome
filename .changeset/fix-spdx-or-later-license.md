---
"@biomejs/biome": patch
---

Fixed [#13428](https://github.com/biomejs/biome/issues/13428): [`noUntrustedLicenses`](https://biomejs.dev/linter/rules/no-untrusted-licenses/) no longer reports SPDX "or later" licenses such as `Apache-2.0+` and `MPL-2.0+` as untrusted. A license with a trailing `+` is now checked like the license without it, so `allow`, `deny`, `requireOsiApproved` and `requireFsfLibre` apply to it too.

# Validate saved format diagnostics

Check retained format diagnostics without opening packages, trust stores or guest components.

```sh
toolcapsule configuration-bundle-verification-diagnostic-check saved-diagnostic.json
```

Add `configuration-bundle-verification-diagnostic-check PATH` and a bounded SDK validator for the published diagnostic schema. Keep the two admitted kinds and five error codes. Read at most 4096 bytes plus a sentinel, reject final symlinks/nonregular files, and return fixed validity-only JSON.

Exit 0 means the supplied format is valid; invalid or unavailable input exits 2 with no success JSON.

Format validity is not proof of the recorded failure or execution authority. Use stable operator-controlled directories: the portable pre-open metadata check is not an atomic no-follow or nonblocking open. No dependencies or runtime capabilities change. Error output for this new command uses kind `configuration_bundle_verification_diagnostic`; it is distinct from the saved input contract.

# Check configuration before packaging or execution

```sh
toolcapsule limits-check --limits limits.json
toolcapsule policy-check --policy policy.json
```

Successful checks print version-1 JSON with kind and valid=true, then exit 0. Policy checks also report allowed_tool_count and denies_all_tools. Errors exit 2 without success JSON. Files are read only and input values are not printed. Policy names use the manifest grammar: 1–64 ASCII lowercase letters, digits or hyphens; duplicates are rejected.

Policy validation is an optional authoring check and does not change runtime admission. Deliberately unusable policies such as a zero component cap may still deny all work at runtime but fail this authoring check. Success is not a security audit, package verification or authority grant. ToolCapsule remains stacked on security PR #18.

## Check the exact bytes of a saved verification record

Use `configuration-bundle-verification-artifact-check` to check both format and
byte identity of an explicitly selected saved bundle verification response or
batch counts receipt, without opening any underlying evidence. Save the expected
SHA-256 through a separately trusted channel; a digest supplied with the same
untrusted file cannot detect coordinated substitution.

```sh
toolcapsule configuration-bundle-verification-artifact-check saved-response.json --kind response --expected-sha256 "$EXPECTED_SHA256"
toolcapsule configuration-bundle-verification-artifact-check saved-counts.json --kind batch-receipt --expected-sha256 "$EXPECTED_BATCH_SHA256"
toolcapsule configuration-bundle-verification-artifact-schema
```

The expected digest is 64 lowercase hexadecimal characters over the exact saved
bytes, including trailing newline and whitespace. Use an operator-controlled
directory and stable path, not a shared or attacker-writable intake directory.
The command rejects a final symlink found before opening and checks that the
opened handle is a regular file. This is not an atomic no-follow or nonblocking
open and does not protect against concurrent path replacement. Input is limited
to 4 KiB. After argument parsing, exit 0 emits a versioned
stdout result, while an input/read/match failure exits 2 with one fixed JSON
diagnostic on stderr and no stdout success. Neither result echoes the digest, input,
path, counts, or verification claims. The output contract includes both cases.
Matching a saved record does not authenticate its writer, confirm its claims,
verify its sources, or grant execution authority. Existing format-only commands
and their output remain unchanged.

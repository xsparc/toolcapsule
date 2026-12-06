# Verification format diagnostics

`toolcapsule configuration-bundle-verification-diagnostic-schema` prints the closed
v1 failure contract shared by saved verification response and batch-receipt checks.
The three fields are schema_version, kind and error. Kind identifies the response
or batch-receipt format; error uses the fixed existing error-code vocabulary.
Failures remain JSON on stderr with exit 2 and no successful stdout. Batch item
categories inside a successful counts receipt retain their separate schema.

The schema does not validate files or assert that an underlying evidence check
ran. Paths, inputs and exception chains are never diagnostic fields. Existing
success receipts, default failure bytes and guest runtime behavior are unchanged.

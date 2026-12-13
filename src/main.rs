use clap::{Args, Parser, Subcommand};
use ed25519_dalek::SigningKey;
use std::{
    io::{self, Write},
    path::PathBuf,
};
use toolcapsule::{
    audit::{AuditCheckpoint, Receipt},
    checkpoint_signing::{MAX_CHECKPOINT_BYTES, MAX_SIGNED_CHECKPOINT_BYTES, SignedCheckpoint},
    mcp::{MAX_FRAME_BYTES, Server},
    package::{MAX_ENVELOPE_BYTES, digest},
    runtime::{Outcome, PreparedTool, Runtime},
    storage::*,
    *,
};

#[derive(Parser)]
#[command(
    version,
    about = "Run signed WASI tools with explicit authority and budgets"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Args)]
struct DifferenceIdentityGate {
    #[arg(long, conflicts_with = "identity")]
    expected_sha256: Option<String>,
    #[arg(long)]
    identity: Option<PathBuf>,
}
impl DifferenceIdentityGate {
    fn verify(&self, raw: &[u8]) -> Result<(), Error> {
        if let Some(expected) = &self.expected_sha256 {
            configuration_identity::verify_expected(raw, expected)?;
        }
        if let Some(path) = &self.identity {
            configuration_identity::verify_record(
                raw,
                &read_file(path, configuration_identity::MAX_IDENTITY_BYTES)?,
            )?;
        }
        Ok(())
    }
}

#[derive(Args)]
struct BundleIdentityGate {
    #[arg(long, conflicts_with = "identity")]
    expected_sha256: Option<String>,
    #[arg(long)]
    identity: Option<PathBuf>,
}
impl BundleIdentityGate {
    fn verify(&self, raw: &[u8]) -> Result<bool, Error> {
        if let Some(expected) = &self.expected_sha256 {
            bundle_identity::verify_expected(raw, expected)?;
        }
        if let Some(path) = &self.identity {
            bundle_identity::verify_record(
                raw,
                &read_file(path, bundle_identity::MAX_IDENTITY_BYTES)?,
            )?;
        }
        Ok(self.expected_sha256.is_some() || self.identity.is_some())
    }
}

#[derive(Subcommand)]
enum Command {
    /// Print the closed bundle and export verification response schema.
    ConfigurationBundleVerificationSchema,
    /// Print the fixed failure contract for saved verification format checks.
    ConfigurationBundleVerificationDiagnosticSchema,
    /// Validate a saved format diagnostic without opening evidence or executing tools.
    ConfigurationBundleVerificationDiagnosticCheck { diagnostic: PathBuf },
    /// Check a saved response's format without verifying any referenced evidence.
    ConfigurationBundleVerificationCheck { response: PathBuf },
    /// Print the JSON Schema for batch verification format counts.
    ConfigurationBundleVerificationBatchSchema,
    /// Check a saved batch receipt's shape and total, not its evidence.
    ConfigurationBundleVerificationBatchCheck { receipt: PathBuf },
    /// Count the format status of up to 32 explicitly selected saved responses.
    ConfigurationBundleVerificationBatch {
        #[arg(required = true, num_args = 1..)]
        responses: Vec<PathBuf>,
    },
    /// Print the closed summary bundle identity schema.
    ConfigurationBundleIdentitySchema,
    /// Print or exclusively export normalized bundle identity.
    ConfigurationBundleIdentity {
        report: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Render a validated bundle without executing a guest.
    ConfigurationBundleRender {
        report: PathBuf,
        #[arg(long, value_parser = ["html", "csv"], default_value = "html")]
        format: String,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        before: Option<PathBuf>,
        #[arg(long)]
        after: Option<PathBuf>,
        #[command(flatten)]
        gate: BundleIdentityGate,
    },
    /// Check exact retained HTML or CSV bytes against a validated bundle.
    ConfigurationBundleVerifyExport {
        report: PathBuf,
        export: PathBuf,
        #[arg(long, value_parser = ["html", "csv"])]
        format: String,
        #[arg(long)]
        before: Option<PathBuf>,
        #[arg(long)]
        after: Option<PathBuf>,
        #[command(flatten)]
        gate: BundleIdentityGate,
    },
    /// Print the portable summary bundle schema.
    ConfigurationBundleSchema,
    /// Retain two summaries and their recomputed difference.
    ConfigurationBundle {
        before: PathBuf,
        after: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Verify a retained summary bundle, optionally against independent summaries.
    ConfigurationBundleVerify {
        report: PathBuf,
        #[arg(long)]
        before: Option<PathBuf>,
        #[arg(long)]
        after: Option<PathBuf>,
        #[command(flatten)]
        gate: BundleIdentityGate,
    },
    /// Print the closed retained difference identity schema.
    ConfigurationDiffIdentitySchema,
    /// Verify exact retained HTML, optionally checking source summaries and identity.
    ConfigurationDiffHtmlVerify {
        report: PathBuf,
        html: PathBuf,
        #[arg(long)]
        before: Option<PathBuf>,
        #[arg(long)]
        after: Option<PathBuf>,
        #[command(flatten)]
        identity_gate: DifferenceIdentityGate,
    },
    /// Print the normalized identity of a validated retained difference.
    ConfigurationDiffIdentity {
        report: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Export canonical CSV from a retained difference.
    ConfigurationDiffCsv {
        report: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        before: Option<PathBuf>,
        #[arg(long)]
        after: Option<PathBuf>,
        #[command(flatten)]
        identity_gate: DifferenceIdentityGate,
    },
    /// Verify exact canonical CSV against a retained difference.
    ConfigurationDiffCsvVerify {
        report: PathBuf,
        csv: PathBuf,
        #[arg(long)]
        before: Option<PathBuf>,
        #[arg(long)]
        after: Option<PathBuf>,
        #[command(flatten)]
        identity_gate: DifferenceIdentityGate,
    },
    /// Render a retained difference, optionally checked against two explicit summaries.
    ConfigurationDiffHtml {
        report: PathBuf,
        #[arg(long)]
        out: PathBuf,
        #[arg(long)]
        before: Option<PathBuf>,
        #[arg(long)]
        after: Option<PathBuf>,
        #[command(flatten)]
        identity_gate: DifferenceIdentityGate,
    },
    /// Check a retained difference without executing or rewriting evidence.
    ConfigurationDiffCheck {
        report: PathBuf,
        #[command(flatten)]
        identity_gate: DifferenceIdentityGate,
    },
    /// Verify a difference against explicit before/after configuration summaries.
    ConfigurationDiffVerify {
        report: PathBuf,
        before: PathBuf,
        after: PathBuf,
        #[command(flatten)]
        identity_gate: DifferenceIdentityGate,
    },
    /// Compare two retained configuration summaries without inferring authority.
    ConfigurationDiff {
        before: PathBuf,
        after: PathBuf,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Print the closed configuration difference schema.
    ConfigurationDiffSchema,
    /// Validate a retained combined configuration result without its source files.
    ConfigurationResultCheck {
        #[arg(long)]
        report: PathBuf,
    },
    /// Recompute a retained summary against explicit configuration sources.
    ConfigurationResultVerify {
        #[arg(long)]
        report: PathBuf,
        #[arg(long)]
        limits: PathBuf,
        #[arg(long)]
        policy: PathBuf,
        #[arg(long)]
        trust: PathBuf,
    },
    /// Print the versioned JSON Schema for validation diagnostics and summaries.
    ValidationSchema,
    /// Check explicit limits, policy and trust independently, then compare budgets.
    ConfigurationCheck {
        #[arg(long)]
        limits: PathBuf,
        #[arg(long)]
        policy: PathBuf,
        #[arg(long)]
        trust: PathBuf,
    },
    /// Check public trust-store encoding without loading signing seeds or executing tools.
    TrustCheck {
        #[arg(long)]
        trust: PathBuf,
        #[arg(long)]
        json_errors: bool,
    },
    /// Compare requested limits with host maxima; fit does not admit a package.
    BudgetFit {
        #[arg(long)]
        limits: PathBuf,
        #[arg(long)]
        policy: PathBuf,
        #[arg(long)]
        json_errors: bool,
    },
    /// Validate a limits file without signing, compiling or executing a tool.
    LimitsCheck {
        #[arg(long)]
        limits: PathBuf,
        #[arg(long)]
        json_errors: bool,
    },
    /// Check host policy authoring errors; does not grant or verify package authority.
    PolicyCheck {
        #[arg(long)]
        policy: PathBuf,
        #[arg(long)]
        json_errors: bool,
    },
    /// Emit current default Limits JSON without creating keys or executing code.
    LimitsTemplate {
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Emit a host policy with an empty tool allowlist; no tool is authorized.
    PolicyTemplate {
        #[arg(long)]
        limits: Option<PathBuf>,
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Generate a signing seed and a separate public trust store. Never overwrites files.
    Keygen {
        #[arg(long)]
        key: PathBuf,
        #[arg(long)]
        trust: PathBuf,
        #[arg(long, default_value = "local")]
        key_id: String,
    },
    /// Create a signed manifest with default or explicitly supplied resource limits.
    Pack {
        #[arg(long)]
        component: PathBuf,
        #[arg(long)]
        name: String,
        #[arg(long, default_value = "0.1.0")]
        version: String,
        #[arg(long, default_value = "A sandboxed WASI tool")]
        description: String,
        /// Closed Limits JSON (at most 4 KiB); requests still require host admission.
        #[arg(long)]
        limits: Option<PathBuf>,
        #[arg(long)]
        key: PathBuf,
        #[arg(long, default_value = "local")]
        key_id: String,
        #[arg(long)]
        out: PathBuf,
    },
    /// Verify package trust and policy without compiling or executing it.
    Verify {
        #[command(flatten)]
        package: PackageArgs,
    },
    /// Verify, compile and check the WASI command interface without running guest code.
    Preflight {
        #[command(flatten)]
        package: PackageArgs,
    },
    /// Execute stdin once, emit structured JSON, and append a digest-only audit record.
    Run {
        #[command(flatten)]
        package: PackageArgs,
        #[arg(long, default_value_t = 0)]
        seed: u64,
        #[arg(long)]
        audit: PathBuf,
        #[arg(long)]
        receipt: Option<PathBuf>,
    },
    /// Re-execute stdin against a successful receipt from the same runtime profile.
    Replay {
        #[command(flatten)]
        package: PackageArgs,
        #[arg(long)]
        receipt: PathBuf,
    },
    /// Serve one verified tool over MCP stdio. Stdout contains only JSON-RPC.
    Mcp {
        #[command(flatten)]
        package: PackageArgs,
        #[arg(long)]
        audit: PathBuf,
    },
    /// Validate an audit chain and print its entry count and checkpoint hash.
    AuditVerify {
        #[arg(long)]
        audit: PathBuf,
        /// Require this saved receipt in the trusted prefix. Requires a checkpoint.
        #[arg(long)]
        receipt: Option<PathBuf>,
        /// Previously retained trusted checkpoint; require this prefix to remain intact.
        #[arg(long)]
        checkpoint: Option<PathBuf>,
        /// Reject appended entries too. Requires an unsigned or signed checkpoint.
        #[arg(long)]
        exact: bool,
        /// Authenticate a checkpoint with the explicitly supplied checkpoint trust store.
        #[arg(long, conflicts_with = "checkpoint", requires = "trust")]
        signed_checkpoint: Option<PathBuf>,
        #[arg(long, requires = "signed_checkpoint")]
        trust: Option<PathBuf>,
    },
    /// Verify a log and write a new unsigned checkpoint for protected retention.
    AuditCheckpoint {
        #[arg(long)]
        audit: PathBuf,
        #[arg(long)]
        out: PathBuf,
    },
    /// Sign an explicit checkpoint offline. Never overwrites the destination.
    AuditCheckpointSign {
        #[arg(long)]
        checkpoint: PathBuf,
        #[arg(long)]
        key: PathBuf,
        #[arg(long, default_value = "local")]
        key_id: String,
        #[arg(long)]
        out: PathBuf,
    },
}

#[derive(Args)]
struct PackageArgs {
    #[arg(long)]
    manifest: PathBuf,
    #[arg(long)]
    component: PathBuf,
    #[arg(long)]
    trust: PathBuf,
    #[arg(long)]
    policy: PathBuf,
}

impl PackageArgs {
    fn verify(&self) -> Result<VerifiedPackage, Error> {
        let trust: TrustStore = read_json(&self.trust, 64 * 1024)?;
        let policy: Policy = read_json(&self.policy, 64 * 1024)?;
        let bytes = read_file(
            &self.component,
            policy.max_component_bytes.min(64 * 1024 * 1024),
        )?;
        VerifiedPackage::verify(
            &read_file(&self.manifest, MAX_ENVELOPE_BYTES)?,
            bytes,
            &trust,
            &policy,
        )
    }
    fn prepare(&self) -> Result<PreparedTool, Error> {
        Runtime::new()?.prepare(self.verify()?)
    }
}

fn emit_template(value: &impl serde::Serialize, out: Option<PathBuf>) -> Result<(), Error> {
    match out {
        Some(path) => write_new(
            &path,
            &serde_json::to_vec_pretty(value).map_err(|_| Error::Format)?,
        ),
        None => print_json(value),
    }
}

fn print_json(value: &impl serde::Serialize) -> Result<(), Error> {
    let mut out = io::stdout().lock();
    serde_json::to_writer(&mut out, value).map_err(|_| Error::Io)?;
    out.write_all(b"\n")
        .and_then(|()| out.flush())
        .map_err(|_| Error::Io)
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::process::ExitCode {
    let cli = Cli::parse();
    let diagnostic = match &cli.command {
        Command::ConfigurationBundleVerificationDiagnosticCheck { .. } => {
            Some("configuration_bundle_verification_diagnostic")
        }
        Command::ConfigurationBundleVerificationBatchCheck { .. } => {
            Some("configuration_bundle_verification_batch_receipt")
        }
        Command::ConfigurationBundleVerificationCheck { .. }
        | Command::ConfigurationBundleVerificationBatch { .. } => {
            Some("configuration_bundle_verification_response")
        }
        Command::ConfigurationBundleIdentity { .. }
        | Command::ConfigurationBundleRender { .. }
        | Command::ConfigurationBundleVerifyExport { .. }
        | Command::ConfigurationBundle { .. }
        | Command::ConfigurationBundleVerify { .. } => Some("configuration_bundle"),
        Command::ConfigurationDiffHtmlVerify { .. }
        | Command::ConfigurationDiffIdentity { .. }
        | Command::ConfigurationDiffCsv { .. }
        | Command::ConfigurationDiffCsvVerify { .. }
        | Command::ConfigurationDiffHtml { .. }
        | Command::ConfigurationDiff { .. }
        | Command::ConfigurationDiffCheck { .. }
        | Command::ConfigurationDiffVerify { .. } => Some("configuration_difference"),
        Command::ConfigurationResultCheck { .. } | Command::ConfigurationResultVerify { .. } => {
            Some("configuration_result")
        }
        Command::TrustCheck {
            json_errors: true, ..
        } => Some("trust"),
        Command::BudgetFit {
            json_errors: true, ..
        } => Some("budget_fit"),
        Command::LimitsCheck {
            json_errors: true, ..
        } => Some("limits"),
        Command::PolicyCheck {
            json_errors: true, ..
        } => Some("policy"),
        _ => None,
    };
    match execute(cli).await {
        Ok(status) => {
            if let Some(kind) = diagnostic.filter(|_| status == 1) {
                json_error(kind, "budget_exceeded");
            }
            std::process::ExitCode::from(status)
        }
        Err(error) => {
            if let Some(kind) = diagnostic {
                let code = configuration::error_code(&error);
                json_error(kind, code);
            } else {
                eprintln!("toolcapsule: {error}");
            }
            std::process::ExitCode::from(2)
        }
    }
}

fn json_error(kind: &str, code: &str) {
    // Fixed vocabulary only: never serialize input values or error chains.
    let value = serde_json::json!({"schema_version": 1, "kind": kind, "error": code});
    let _ = writeln!(io::stderr().lock(), "{value}");
}

async fn execute(cli: Cli) -> Result<u8, Error> {
    match cli.command {
        Command::ConfigurationBundleVerificationDiagnosticCheck { diagnostic } => {
            // Stable operator-controlled directories are required: the portable
            // pre-open check is not an atomic no-follow/nonblocking open.
            if !std::fs::symlink_metadata(&diagnostic).is_ok_and(|m| m.is_file()) {
                return Err(Error::Io);
            }
            let file = std::fs::File::open(&diagnostic).map_err(|_| Error::Io)?;
            let metadata = file.metadata().map_err(|_| Error::Io)?;
            if !metadata.is_file() {
                return Err(Error::Io);
            }
            if metadata.len() > bundle_verification::MAX_RESPONSE_BYTES as u64 {
                return Err(Error::InputLimit);
            }
            let raw = read_bounded(&file, bundle_verification::MAX_RESPONSE_BYTES)?;
            let finished = file.metadata().map_err(|_| Error::Io)?;
            if raw.len() as u64 != metadata.len()
                || finished.len() != metadata.len()
                || finished.modified().map_err(|_| Error::Io)?
                    != metadata.modified().map_err(|_| Error::Io)?
            {
                return Err(Error::Io);
            }
            bundle_verification::check_diagnostic(&raw)?;
            print_json(&serde_json::json!({
                "schema_version": 1,
                "valid": true,
                "interpretation": "verification_diagnostic_validity_only"
            }))?;
        }
        Command::ConfigurationBundleVerificationDiagnosticSchema => {
            print_json(
                &serde_json::from_str::<serde_json::Value>(include_str!(
                    "../schemas/configuration-bundle-verification-diagnostic.schema.json"
                ))
                .map_err(|_| Error::Format)?,
            )?;
        }
        Command::ConfigurationBundleVerificationSchema => {
            print_json(&bundle_verification::schema())?
        }
        Command::ConfigurationBundleVerificationCheck { response } => {
            let raw = read_file(&response, bundle_verification::MAX_RESPONSE_BYTES)?;
            bundle_verification::read_response(&raw)?;
            print_json(&serde_json::json!({
                "schema_version": 1,
                "valid": true,
                "interpretation": "verification_response_validity_only"
            }))?;
        }
        Command::ConfigurationBundleVerificationBatchSchema => {
            print_json(&bundle_verification::batch_schema())?;
        }
        Command::ConfigurationBundleVerificationBatchCheck { receipt } => {
            // As with batch inputs, require a regular final component before opening.
            if !std::fs::symlink_metadata(&receipt).is_ok_and(|m| m.is_file()) {
                return Err(Error::Io);
            }
            let raw = read_file(&receipt, bundle_verification::MAX_RESPONSE_BYTES)?;
            bundle_verification::check_batch_receipt(&raw)?;
            print_json(&serde_json::json!({
                "schema_version": 1,
                "valid": true,
                "interpretation": "verification_batch_receipt_validity_only"
            }))?;
        }
        Command::ConfigurationBundleVerificationBatch { responses } => {
            if responses.len() > bundle_verification::MAX_BATCH_RESPONSES {
                return Err(Error::InputLimit);
            }
            let mut format_valid = 0;
            let mut invalid_format = 0;
            let mut oversized = 0;
            let mut unreadable = 0;
            for path in &responses {
                // Do not intentionally open directories, devices, FIFOs or final symlinks.
                if !std::fs::symlink_metadata(path).is_ok_and(|m| m.is_file()) {
                    unreadable += 1;
                    continue;
                }
                match read_file(path, bundle_verification::MAX_RESPONSE_BYTES)
                    .and_then(|bytes| bundle_verification::read_response(&bytes))
                {
                    Ok(_) => format_valid += 1,
                    Err(Error::InputLimit) => oversized += 1,
                    Err(Error::Format) => invalid_format += 1,
                    Err(_) => unreadable += 1,
                }
            }
            print_json(&serde_json::json!({
                "schema_version": 1,
                "format_valid": format_valid,
                "invalid_format": invalid_format,
                "oversized": oversized,
                "unreadable": unreadable,
                "total": responses.len(),
                "interpretation": bundle_verification::BATCH_INTERPRETATION
            }))?;
            return Ok(if format_valid == responses.len() {
                0
            } else {
                2
            });
        }
        Command::ConfigurationBundleIdentitySchema => print_json(&bundle_identity::schema())?,
        Command::ConfigurationBundleIdentity { report, out } => {
            let raw = read_file(&report, configuration_bundle::MAX_BUNDLE_BYTES)?;
            let record = bundle_identity::identity(&raw)?;
            if let Some(path) = out {
                let mut bytes = serde_json::to_vec_pretty(&record).map_err(|_| Error::Format)?;
                bytes.push(b'\n');
                bundle_identity::read_identity(&bytes)?;
                write_new(&path, &bytes)?;
            } else {
                print_json(&record)?;
            }
        }
        Command::ConfigurationBundleRender {
            report,
            format,
            out,
            before,
            after,
            gate,
        } => {
            let raw = read_file(&report, configuration_bundle::MAX_BUNDLE_BYTES)?;
            gate.verify(&raw)?;
            let sources = read_summary_pair(before, after)?;
            let pair = sources.as_ref().map(|(a, b)| (a.as_slice(), b.as_slice()));
            write_new(&out, &configuration_bundle::render(&raw, &format, pair)?)?;
        }
        Command::ConfigurationBundleVerifyExport {
            report,
            export,
            format,
            before,
            after,
            gate,
        } => {
            let raw = read_file(&report, configuration_bundle::MAX_BUNDLE_BYTES)?;
            let identity_checked = gate.verify(&raw)?;
            let retained = read_file(&export, configuration_review::MAX_HTML_BYTES)?;
            let sources = read_summary_pair(before, after)?;
            let pair = sources.as_ref().map(|(a, b)| (a.as_slice(), b.as_slice()));
            configuration_bundle::verify_export(&raw, &retained, &format, pair)?;
            print_json(
                &serde_json::json!({"schema_version":1,"verified":true,"kind":"configuration_bundle_export",
                "source_checked":sources.is_some(),"identity_checked":identity_checked,"interpretation":"summary_consistency_not_source_identity_or_authority"}),
            )?;
        }
        Command::ConfigurationBundleSchema => print_json(&configuration_bundle::schema())?,
        Command::ConfigurationBundle { before, after, out } => {
            let bytes = configuration_bundle::encode(
                &read_file(&before, configuration::MAX_RESULT_BYTES)?,
                &read_file(&after, configuration::MAX_RESULT_BYTES)?,
            )?;
            write_new(&out, &bytes)?;
        }
        Command::ConfigurationBundleVerify {
            report,
            before,
            after,
            gate,
        } => {
            let raw = read_file(&report, configuration_bundle::MAX_BUNDLE_BYTES)?;
            let identity_checked = gate.verify(&raw)?;
            configuration_bundle::read_bundle(&raw)?;
            let sources = read_summary_pair(before, after)?;
            if let Some((a, b)) = &sources {
                configuration_bundle::verify_sources(&raw, a, b)?;
            }
            print_json(
                &serde_json::json!({"schema_version":1,"kind":"configuration_bundle","verified":true,
                "source_checked":sources.is_some(),"identity_checked":identity_checked,"interpretation":"summary_consistency_not_source_identity_or_authority"}),
            )?;
        }
        Command::ConfigurationDiffIdentitySchema => print_json(&configuration_identity::schema())?,
        Command::ConfigurationDiffHtmlVerify {
            report,
            html,
            before,
            after,
            identity_gate,
        } => {
            let raw = read_file(&report, configuration_diff::MAX_DIFF_BYTES)?;
            identity_gate.verify(&raw)?;
            let sources = read_summary_pair(before, after)?;
            configuration_review::verify(
                &raw,
                &read_file(&html, configuration_review::MAX_HTML_BYTES)?,
                sources.as_ref().map(|(a, b)| (a.as_slice(), b.as_slice())),
            )?;
            print_json(
                &serde_json::json!({"schema_version":1,"kind":"configuration_difference","verified":true,"interpretation":"summary_changes_not_source_identity_or_authority"}),
            )?;
        }
        Command::ConfigurationDiffIdentity { report, out } => {
            let record = configuration_identity::identity(&read_file(
                &report,
                configuration_diff::MAX_DIFF_BYTES,
            )?)?;
            if let Some(path) = out {
                let mut bytes = serde_json::to_vec_pretty(&record).map_err(|_| Error::Format)?;
                bytes.push(b'\n');
                configuration_identity::read_identity(&bytes)?;
                write_new(&path, &bytes)?;
            } else {
                print_json(&record)?;
            }
        }
        Command::ConfigurationDiffCsv {
            report,
            out,
            before,
            after,
            identity_gate,
        } => {
            let raw = read_file(&report, configuration_diff::MAX_DIFF_BYTES)?;
            identity_gate.verify(&raw)?;
            let sources = read_summary_pair(before, after)?;
            let csv = configuration_csv::render(
                &raw,
                sources.as_ref().map(|(a, b)| (a.as_slice(), b.as_slice())),
            )?;
            write_new(&out, &csv)?;
        }
        Command::ConfigurationDiffCsvVerify {
            report,
            csv,
            before,
            after,
            identity_gate,
        } => {
            let raw = read_file(&report, configuration_diff::MAX_DIFF_BYTES)?;
            identity_gate.verify(&raw)?;
            let csv = read_file(&csv, configuration_csv::MAX_CSV_BYTES)?;
            let sources = read_summary_pair(before, after)?;
            configuration_csv::verify(
                &raw,
                &csv,
                sources.as_ref().map(|(a, b)| (a.as_slice(), b.as_slice())),
            )?;
            print_json(
                &serde_json::json!({"schema_version":1,"kind":"configuration_difference","verified":true,"interpretation":"summary_changes_not_source_identity_or_authority"}),
            )?;
        }
        Command::ConfigurationDiffHtml {
            report,
            out,
            before,
            after,
            identity_gate,
        } => {
            let raw = read_file(&report, configuration_diff::MAX_DIFF_BYTES)?;
            identity_gate.verify(&raw)?;
            let sources = match (before, after) {
                (None, None) => None,
                (Some(before), Some(after)) => Some((
                    read_file(&before, configuration::MAX_RESULT_BYTES)?,
                    read_file(&after, configuration::MAX_RESULT_BYTES)?,
                )),
                _ => return Err(Error::Format),
            };
            let html = configuration_review::render(
                &raw,
                sources.as_ref().map(|(a, b)| (a.as_slice(), b.as_slice())),
            )?;
            write_new(&out, html.as_bytes())?;
        }
        Command::ConfigurationDiffCheck {
            report,
            identity_gate,
        } => {
            let raw = read_file(&report, configuration_diff::MAX_DIFF_BYTES)?;
            identity_gate.verify(&raw)?;
            configuration_diff::read_difference(&raw)?;
            print_json(
                &serde_json::json!({"schema_version":1,"kind":"configuration_difference","verified":true,
                "interpretation":"summary_changes_not_source_identity_or_authority"}),
            )?;
        }
        Command::ConfigurationDiffVerify {
            report,
            before,
            after,
            identity_gate,
        } => {
            let raw = read_file(&report, configuration_diff::MAX_DIFF_BYTES)?;
            identity_gate.verify(&raw)?;
            configuration_diff::verify_difference(
                &raw,
                &read_file(&before, configuration::MAX_RESULT_BYTES)?,
                &read_file(&after, configuration::MAX_RESULT_BYTES)?,
            )?;
            print_json(
                &serde_json::json!({"schema_version":1,"kind":"configuration_difference","verified":true,
                "interpretation":"summary_changes_not_source_identity_or_authority"}),
            )?;
        }
        Command::ConfigurationDiffSchema => print_json(&configuration_diff::schema())?,
        Command::ConfigurationDiff { before, after, out } => {
            let bytes = configuration_diff::encode(
                &read_file(&before, configuration::MAX_RESULT_BYTES)?,
                &read_file(&after, configuration::MAX_RESULT_BYTES)?,
            )?;
            if let Some(path) = out {
                write_new(&path, &bytes)?;
            } else {
                io::stdout()
                    .lock()
                    .write_all(&bytes)
                    .map_err(|_| Error::Io)?;
            }
        }
        Command::ConfigurationResultCheck { report } => {
            configuration::read_result(&read_file(&report, configuration::MAX_RESULT_BYTES)?)?;
            print_json(
                &serde_json::json!({"schema_version":1,"kind":"configuration_result","valid":true,"interpretation":"local_consistency_only"}),
            )?;
        }
        Command::ConfigurationResultVerify {
            report,
            limits,
            policy,
            trust,
        } => {
            configuration::verify_result(
                &read_file(&report, configuration::MAX_RESULT_BYTES)?,
                &limits,
                &policy,
                &trust,
            )?;
            print_json(
                &serde_json::json!({"schema_version":1,"kind":"configuration_result","verified":true,"interpretation":"local_source_consistency_only"}),
            )?;
        }
        Command::ValidationSchema => print_json(&configuration::schema())?,
        Command::ConfigurationCheck {
            limits,
            policy,
            trust,
        } => {
            let (report, status) = configuration::check(&limits, &policy, &trust);
            print_json(&report)?;
            return Ok(status);
        }
        Command::TrustCheck { trust, .. } => {
            let count =
                trust_check::check_trust(&read_file(&trust, trust_check::MAX_TRUST_BYTES)?)?;
            print_json(
                &serde_json::json!({"schema_version": 1, "kind": "trust", "valid": true,
                "key_count": count, "denies_all_signers": count == 0}),
            )?;
        }
        Command::BudgetFit { limits, policy, .. } => {
            let limits: Limits = read_json(&limits, 4096)?;
            let policy: Policy = read_json(&policy, 64 * 1024)?;
            policy.validate()?;
            let exceeded = limits.exceeded_fields(&policy.max_limits)?;
            let fits = exceeded.is_empty();
            print_json(
                &serde_json::json!({"schema_version": 1, "kind": "budget_fit",
                "fits": fits, "exceeded_fields": exceeded, "package_admission": "not_checked"}),
            )?;
            return Ok(u8::from(!fits));
        }
        Command::LimitsCheck { limits, .. } => {
            read_json::<Limits>(&limits, 4096)?.validate()?;
            print_json(&serde_json::json!({"schema_version": 1, "kind": "limits", "valid": true}))?;
        }
        Command::PolicyCheck { policy, .. } => {
            let policy: Policy = read_json(&policy, 64 * 1024)?;
            policy.validate()?;
            print_json(&serde_json::json!({
                "schema_version": 1, "kind": "policy", "valid": true,
                "allowed_tool_count": policy.allowed_tools.len(),
                "denies_all_tools": policy.allowed_tools.is_empty()
            }))?;
        }
        Command::LimitsTemplate { out } => {
            let limits = Limits::default();
            limits.validate()?;
            emit_template(&limits, out)?;
        }
        Command::PolicyTemplate { limits, out } => {
            let max_limits: Limits = match limits {
                Some(path) => read_json(&path, 4096)?,
                None => Limits::default(),
            };
            max_limits.validate()?;
            emit_template(
                &Policy {
                    max_limits,
                    ..Policy::default()
                },
                out,
            )?;
        }
        Command::Keygen { key, trust, key_id } => {
            if key_id.is_empty() || key_id.len() > 64 {
                return Err(Error::Format);
            }
            // Fail before creating either file when a destination already exists.
            if key == trust || key.exists() || trust.exists() {
                return Err(Error::Io);
            }
            let mut bytes = [0u8; 32];
            getrandom::fill(&mut bytes).map_err(|_| Error::Runtime)?;
            let signing = SigningKey::from_bytes(&bytes);
            let keys: TrustStore =
                [(key_id, hex::encode(signing.verifying_key().to_bytes()))].into();
            write_new(&key, hex::encode(bytes).as_bytes())?;
            write_new(
                &trust,
                &serde_json::to_vec_pretty(&keys).map_err(|_| Error::Format)?,
            )?;
        }
        Command::Pack {
            component,
            name,
            version,
            description,
            limits,
            key,
            key_id,
            out,
        } => {
            let limits: Limits = match limits {
                Some(path) => read_json(&path, 4096)?,
                None => Limits::default(),
            };
            limits.validate()?;
            let key = read_file(&key, 128)?;
            let key: [u8; 32] =
                hex::decode(std::str::from_utf8(&key).map_err(|_| Error::Format)?.trim())
                    .map_err(|_| Error::Format)?
                    .try_into()
                    .map_err(|_| Error::Format)?;
            let manifest = Manifest {
                schema_version: 1,
                name,
                version,
                description,
                abi: "wasi:cli/command@0.2".into(),
                component_sha256: digest(&read_file(&component, 16 * 1024 * 1024)?),
                capabilities: Capabilities::default(),
                limits,
            };
            let signed = SignedManifest::sign(&manifest, &key_id, &SigningKey::from_bytes(&key))?;
            write_new(
                &out,
                &serde_json::to_vec_pretty(&signed).map_err(|_| Error::Format)?,
            )?;
        }
        Command::Verify { package } => {
            let package = package.verify()?;
            print_json(
                &serde_json::json!({"verified":true,"name":package.manifest().name,"manifest_sha256":package.manifest_sha256()}),
            )?;
        }
        Command::Preflight { package } => {
            let package = package.verify()?;
            print_json(&Runtime::new()?.preflight(package)?)?;
        }
        Command::Run {
            package,
            seed,
            audit,
            receipt,
        } => {
            let tool = package.prepare()?;
            let input = read_bounded(io::stdin().lock(), tool.manifest().limits.input_bytes)?;
            let result = tool.run(&input, seed).await?;
            let record = Receipt::new(&tool, &input, seed, &result);
            append_audit(&audit, record.clone())?;
            if let Some(path) = receipt {
                write_new(
                    &path,
                    &serde_json::to_vec_pretty(&record).map_err(|_| Error::Format)?,
                )?;
            }
            print_json(
                &serde_json::json!({"outcome":result.outcome,"stdout":String::from_utf8_lossy(&result.stdout),
                "stderr":String::from_utf8_lossy(&result.stderr),"fuel_consumed":result.fuel_consumed,"receipt":record}),
            )?;
            return Ok(u8::from(result.outcome != Outcome::Success));
        }
        Command::Replay { package, receipt } => {
            let tool = package.prepare()?;
            let receipt: Receipt = read_json(&receipt, 64 * 1024)?;
            let input = read_bounded(io::stdin().lock(), tool.manifest().limits.input_bytes)?;
            receipt.replay(&tool, &input).await?;
            print_json(&serde_json::json!({"matched":true}))?;
        }
        Command::Mcp { package, audit } => {
            let mut server = Server::new(package.prepare()?, audit);
            let mut input = io::stdin().lock();
            while let Some(frame) = read_frame(&mut input, MAX_FRAME_BYTES)? {
                if let Some(response) = server.handle(&frame).await {
                    print_json(&response)?;
                }
            }
        }
        Command::AuditVerify {
            audit,
            receipt,
            checkpoint,
            exact,
            signed_checkpoint,
            trust,
        } => {
            if (exact || receipt.is_some()) && checkpoint.is_none() && signed_checkpoint.is_none() {
                return Err(Error::Format);
            }
            let bytes = read_file(&audit, MAX_AUDIT_BYTES)?;
            let anchor = match (signed_checkpoint, trust) {
                (Some(path), Some(trust)) => Some(SignedCheckpoint::verify(
                    &read_file(&path, MAX_SIGNED_CHECKPOINT_BYTES)?,
                    &read_json(&trust, 64 * 1024)?,
                )?),
                _ => None,
            };
            let anchor = match (anchor, checkpoint) {
                (Some(anchor), _) => Some(anchor),
                (None, Some(path)) => {
                    Some(read_json::<AuditCheckpoint>(&path, MAX_CHECKPOINT_BYTES)?)
                }
                (None, None) => None,
            };
            let (entries, checkpoint) = match (anchor, receipt) {
                (Some(anchor), Some(path)) => {
                    let expected: Receipt = read_json(&path, 64 * 1024)?;
                    verify_receipt_against(&bytes, &anchor, exact, &expected)?
                }
                (Some(anchor), None) => verify_log_against(&bytes, &anchor, exact)?,
                (None, None) => verify_log(&bytes)?,
                (None, Some(_)) => return Err(Error::Format),
            };
            print_json(&serde_json::json!({"entries":entries,"checkpoint":checkpoint}))?;
        }
        Command::AuditCheckpoint { audit, out } => {
            let checkpoint = checkpoint_log(&read_file(&audit, MAX_AUDIT_BYTES)?)?;
            write_new(
                &out,
                &serde_json::to_vec_pretty(&checkpoint).map_err(|_| Error::Audit)?,
            )?;
            print_json(&checkpoint)?;
        }
        Command::AuditCheckpointSign {
            checkpoint,
            key,
            key_id,
            out,
        } => {
            let checkpoint: AuditCheckpoint = read_json(&checkpoint, MAX_CHECKPOINT_BYTES)?;
            let bytes = read_file(&key, 128)?;
            let seed: [u8; 32] = hex::decode(
                std::str::from_utf8(&bytes)
                    .map_err(|_| Error::Format)?
                    .trim(),
            )
            .map_err(|_| Error::Format)?
            .try_into()
            .map_err(|_| Error::Format)?;
            let signed =
                SignedCheckpoint::sign(&checkpoint, &key_id, &SigningKey::from_bytes(&seed))?;
            write_new(
                &out,
                &serde_json::to_vec_pretty(&signed).map_err(|_| Error::Format)?,
            )?;
            print_json(
                &serde_json::json!({"signed":true,"key_id":key_id,"entries":checkpoint.entries}),
            )?;
        }
    }
    Ok(0)
}

type SummaryPair = (Vec<u8>, Vec<u8>);

fn read_summary_pair(
    before: Option<PathBuf>,
    after: Option<PathBuf>,
) -> Result<Option<SummaryPair>, Error> {
    match (before, after) {
        (None, None) => Ok(None),
        (Some(a), Some(b)) => Ok(Some((
            read_file(&a, configuration::MAX_RESULT_BYTES)?,
            read_file(&b, configuration::MAX_RESULT_BYTES)?,
        ))),
        _ => Err(Error::Format),
    }
}

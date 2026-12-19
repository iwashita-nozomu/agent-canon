// @dependency-start
// contract implementation
// responsibility Compares Codex session token footprints and optionally writes an explicit Markdown report.
// upstream design ../../../../../agents/skills/tokens.md defines the token comparison protocol
// upstream implementation python_cli_integer.rs parses options and exactly divides Python integers
// upstream implementation python_cli_options.rs resolves Python argparse option prefixes
// upstream implementation python_json.rs preserves Python JSON values and float formatting
// upstream implementation python_text.rs preserves Python-compatible whitespace and line splitting
// upstream implementation path_resolution.rs preserves non-strict resolved paths
// upstream reference ../../../../../tests/fixtures/python_integer_division/python_golden.json freezes CPython threshold ratio inputs
// downstream implementation main.rs exposes the token footprint CLI
// downstream implementation ./agent_runtime_dashboard.rs records the native command
// downstream implementation ../../../../../tests/agent_tools/test_compare_codex_token_footprints.py preserves the CLI scenarios
// @dependency-end

use crate::python_cli_integer;
use crate::python_cli_options::{resolve_long_option_prefix, LongOptionError};
use crate::python_text::{python_splitlines, python_strip};
use agent_canon::path_resolution::{python_glob_paths, resolve_non_strict};
use agent_canon::python_json::{parse_json, JsonNumber, JsonValue};
use rustpython_ast::bigint::BigInt;
use rustpython_literal::format::Case as FloatFormatCase;
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const TARGET_RATIO: f64 = 0.5;
const DEFAULT_MOVING_AVERAGE_WINDOW: i64 = 5;
const SECONDS_PER_DAY: i64 = 24 * 60 * 60;
const REPORT_OWNER: &str = "../../tools/runtime/dispatch/agent-canon/src/token_footprints.rs";
const HELP: &str = "usage: compare_codex_token_footprints.py [-h] [--baseline-session BASELINE_SESSION]\n                                               [--candidate-session CANDIDATE_SESSION]\n                                               [--session-glob SESSION_GLOB]\n                                               [--moving-average-window MOVING_AVERAGE_WINDOW]\n                                               [--recent-days RECENT_DAYS]\n                                               [--report-out REPORT_OUT]\n\nCompare or summarize Codex session token footprints.\n\noptions:\n  -h, --help            show this help message and exit\n  --baseline-session BASELINE_SESSION\n                        Baseline Codex session JSONL file.\n  --candidate-session CANDIDATE_SESSION\n                        Candidate Codex session JSONL file.\n  --session-glob SESSION_GLOB\n                        Session JSONL glob for summary mode. May be repeated.\n                        When set, the tool emits token usage moving-average\n                        evidence.\n  --moving-average-window MOVING_AVERAGE_WINDOW\n                        Session window size for token summary moving averages.\n  --recent-days RECENT_DAYS\n                        Only include session files modified within this many\n                        days in summary mode. Uses file mtime so long-running\n                        sessions stay visible.\n  --report-out REPORT_OUT\n                        Optional Markdown report path for the comparison or\n                        summary.\n";

#[derive(Clone, Debug, Eq, PartialEq)]
struct TokenFootprint {
    session_file: PathBuf,
    input_tokens: BigInt,
    cached_input_tokens: BigInt,
    output_tokens: BigInt,
    reasoning_output_tokens: BigInt,
    total_tokens: BigInt,
    token_event_count: BigInt,
}

#[derive(Clone, Copy)]
enum OptionName {
    Help,
    BaselineSession,
    CandidateSession,
    SessionGlob,
    MovingAverageWindow,
    RecentDays,
    ReportOut,
}

struct CliOptions {
    baseline_session: Option<String>,
    candidate_session: Option<String>,
    session_globs: Vec<String>,
    moving_average_window: BigInt,
    recent_days: Option<BigInt>,
    report_out: Option<String>,
}

struct SessionCollection {
    footprints: Vec<TokenFootprint>,
    excluded_count: usize,
}

impl Default for CliOptions {
    fn default() -> Self {
        Self {
            baseline_session: None,
            candidate_session: None,
            session_globs: Vec::new(),
            moving_average_window: BigInt::from(DEFAULT_MOVING_AVERAGE_WINDOW),
            recent_days: None,
            report_out: None,
        }
    }
}

enum SessionError {
    Value(String),
    Io(String),
}

impl SessionError {
    fn message(&self) -> &str {
        match self {
            Self::Value(message) | Self::Io(message) => message,
        }
    }
}

/// Run the native token-footprint command and return its process exit code.
pub fn run(args: &[String]) -> i32 {
    let options = match parse_arguments(args) {
        Ok(None) => {
            print!("{HELP}");
            return 0;
        }
        Ok(Some(options)) => options,
        Err(error) => return usage_error(&error),
    };

    if !options.session_globs.is_empty() {
        return run_summary(options);
    }
    let (Some(baseline), Some(candidate)) = (
        options.baseline_session.as_deref(),
        options.candidate_session.as_deref(),
    ) else {
        eprintln!(
            "--baseline-session and --candidate-session are required unless --session-glob is set"
        );
        return 1;
    };

    let baseline_path = match resolve_non_strict(Path::new(baseline)) {
        Ok(path) => path,
        Err(error) => return command_error(error),
    };
    let candidate_path = match resolve_non_strict(Path::new(candidate)) {
        Ok(path) => path,
        Err(error) => return command_error(error),
    };
    let baseline = match parse_token_usage(&baseline_path) {
        Ok(footprint) => footprint,
        Err(error) => return print_unmeasured_comparison("baseline", 0, 1, error.message()),
    };
    let candidate = match parse_token_usage(&candidate_path) {
        Ok(footprint) => footprint,
        Err(error) => return print_unmeasured_comparison("candidate", 1, 1, error.message()),
    };
    let (value, status) = if let Some(report_path) = options.report_out.as_deref() {
        let value = match ratio(&candidate.total_tokens, &baseline.total_tokens) {
            Ok(value) => value,
            Err(error) => return print_unmeasured_comparison("comparison", 2, 0, &error),
        };
        let status = comparison_status(value);
        if let Err(error) = prepare_report_parent(Path::new(report_path)) {
            return command_error(error);
        }
        let report = render_report(&baseline, &candidate, value, status);
        if let Err(error) = write_report(Path::new(report_path), &report) {
            return command_error(error);
        }
        (value, status)
    } else {
        let value = match ratio(&candidate.total_tokens, &baseline.total_tokens) {
            Ok(value) => value,
            Err(error) => return print_unmeasured_comparison("comparison", 2, 0, &error),
        };
        (value, comparison_status(value))
    };
    print!(
        "{}",
        comparison_status_text(&baseline, &candidate, value, status)
    );
    if status == "fail" {
        1
    } else {
        0
    }
}

fn run_summary(options: CliOptions) -> i32 {
    let collection = match read_session_globs(&options.session_globs, options.recent_days.as_ref())
    {
        Ok(collection) => collection,
        Err(error) => return command_error(error),
    };
    if collection.footprints.is_empty() {
        let status = format!(
            "TOKEN_USAGE_SUMMARY=unmeasured\nTOKEN_USAGE_SESSION_COUNT=0\nTOKEN_USAGE_VALID_SESSION_COUNT=0\nTOKEN_USAGE_EXCLUDED_SESSION_COUNT={}\nNEXT_ACTION=inspect_excluded_session_evidence\n",
            collection.excluded_count
        );
        if let Some(report_path) = options.report_out.as_deref() {
            if let Err(error) = prepare_report_parent(Path::new(report_path)) {
                return command_error(error);
            }
            if let Err(error) = write_report(
                Path::new(report_path),
                &unmeasured_summary_report(collection.excluded_count),
            ) {
                return command_error(error);
            }
        }
        print!("{status}");
        return 1;
    }
    if let Some(report_path) = options.report_out.as_deref() {
        if let Err(error) = prepare_report_parent(Path::new(report_path)) {
            return command_error(error);
        }
        let report = match render_summary_report(
            &collection.footprints,
            collection.excluded_count,
            &options.moving_average_window,
            options.recent_days.as_ref(),
        ) {
            Ok(report) => report,
            Err(error) => return command_error(error),
        };
        if let Err(error) = write_report(Path::new(report_path), &report) {
            return command_error(error);
        }
    }
    let status = match summary_status_text(
        &collection.footprints,
        collection.excluded_count,
        &options.moving_average_window,
        options.recent_days.as_ref(),
    ) {
        Ok(status) => status,
        Err(error) => return command_error(error),
    };
    print!("{status}");
    if collection.excluded_count > 0 {
        print!(
            "TOKEN_USAGE_VALID_SESSION_COUNT={}\nTOKEN_USAGE_EXCLUDED_SESSION_COUNT={}\n",
            collection.footprints.len(),
            collection.excluded_count
        );
    }
    0
}

fn parse_arguments(args: &[String]) -> Result<Option<CliOptions>, String> {
    const OPTIONS: &[(&str, OptionName)] = &[
        ("--help", OptionName::Help),
        ("--baseline-session", OptionName::BaselineSession),
        ("--candidate-session", OptionName::CandidateSession),
        ("--session-glob", OptionName::SessionGlob),
        ("--moving-average-window", OptionName::MovingAverageWindow),
        ("--recent-days", OptionName::RecentDays),
        ("--report-out", OptionName::ReportOut),
    ];

    let mut options = CliOptions::default();
    let mut index = 0;
    while index < args.len() {
        let argument = &args[index];
        if argument == "-h" {
            return Ok(None);
        }
        if let Some(value) = argument.strip_prefix("-h=") {
            return Err(format!(
                "argument -h/--help: ignored explicit argument '{value}'"
            ));
        }
        let (option, inline_value) = argument
            .split_once('=')
            .map_or((argument.as_str(), None), |(option, value)| {
                (option, Some(value.to_owned()))
            });
        if !option.starts_with("--") {
            return Err(format!("unrecognized arguments: {argument}"));
        }
        let name = resolve_long_option_prefix(option, OPTIONS).map_err(|error| match error {
            LongOptionError::Unrecognized => format!("unrecognized arguments: {option}"),
            LongOptionError::Ambiguous(options) => format!(
                "ambiguous option: {option} could match {}",
                options.join(", ")
            ),
        })?;
        if matches!(name, OptionName::Help) {
            return match inline_value {
                Some(value) => Err(format!(
                    "argument -h/--help: ignored explicit argument '{value}'"
                )),
                None => Ok(None),
            };
        }
        let value = match inline_value {
            Some(value) => value,
            None => {
                index += 1;
                let Some(value) = args.get(index) else {
                    return Err(format!("argument {option}: expected one argument"));
                };
                if value.starts_with("--") || value == "-h" {
                    return Err(format!("argument {option}: expected one argument"));
                }
                value.clone()
            }
        };
        match name {
            OptionName::Help => unreachable!("help option returns before assigning a value"),
            OptionName::BaselineSession => options.baseline_session = Some(value),
            OptionName::CandidateSession => options.candidate_session = Some(value),
            OptionName::SessionGlob => options.session_globs.push(value),
            OptionName::MovingAverageWindow => {
                options.moving_average_window = parse_integer_option(option, &value)?;
            }
            OptionName::RecentDays => {
                options.recent_days = Some(parse_integer_option(option, &value)?);
            }
            OptionName::ReportOut => options.report_out = Some(value),
        }
        index += 1;
    }
    Ok(Some(options))
}

fn parse_integer_option(option: &str, value: &str) -> Result<BigInt, String> {
    python_cli_integer::parse(value)
        .ok_or_else(|| format!("argument {option}: invalid int value: '{value}'"))
}

fn usage_error(message: &str) -> i32 {
    eprintln!("{HELP}compare_codex_token_footprints.py: error: {message}");
    2
}

fn command_error(message: String) -> i32 {
    eprintln!("compare-codex-token-footprints: {message}");
    1
}

fn print_unmeasured_comparison(
    input: &str,
    valid_count: usize,
    excluded_count: usize,
    reason: &str,
) -> i32 {
    println!("TOKEN_FOOTPRINT_COMPARISON=unmeasured");
    println!("TOKEN_FOOTPRINT_INVALID_INPUT={input}");
    println!("TOKEN_FOOTPRINT_VALID_INPUT_COUNT={valid_count}");
    println!("TOKEN_FOOTPRINT_EXCLUDED_INPUT_COUNT={excluded_count}");
    eprintln!("compare-codex-token-footprints: unmeasured: {reason}");
    1
}

fn parse_token_usage(session_file: &Path) -> Result<TokenFootprint, SessionError> {
    if !session_file.is_file() {
        return Err(SessionError::Io(format!(
            "session file not found: {}",
            session_file.display()
        )));
    }
    let source = fs::read_to_string(session_file).map_err(|error| {
        let message = format!("cannot read {}: {error}", session_file.display());
        if error.kind() == io::ErrorKind::InvalidData {
            SessionError::Value(message)
        } else {
            SessionError::Io(message)
        }
    })?;
    let mut last = None;
    let mut last_total_tokens = None;
    let mut token_event_count = BigInt::from(0_u8);
    for raw_line in python_splitlines(&source) {
        let line = python_strip(raw_line);
        if line.is_empty() {
            continue;
        }
        let loaded = parse_json(line).map_err(SessionError::Value)?;
        if !object_member(&loaded, "type").is_some_and(|value| string_equals(value, "event_msg")) {
            continue;
        }
        let Some(payload) = object_member(&loaded, "payload") else {
            continue;
        };
        if !object_member(payload, "type").is_some_and(|value| string_equals(value, "token_count"))
        {
            continue;
        }
        token_event_count += BigInt::from(1_u8);
        let total_usage = object_member(payload, "info")
            .and_then(|info| object_member(info, "total_token_usage"));
        last_total_tokens = Some(nonnegative_json_integer(
            total_usage.and_then(|usage| object_member(usage, "total_tokens")),
        ));
        last = Some(TokenUsage {
            input_tokens: token_int(
                total_usage.and_then(|usage| object_member(usage, "input_tokens")),
            )
            .map_err(SessionError::Value)?,
            cached_input_tokens: token_int(
                total_usage.and_then(|usage| object_member(usage, "cached_input_tokens")),
            )
            .map_err(SessionError::Value)?,
            output_tokens: token_int(
                total_usage.and_then(|usage| object_member(usage, "output_tokens")),
            )
            .map_err(SessionError::Value)?,
            reasoning_output_tokens: token_int(
                total_usage.and_then(|usage| object_member(usage, "reasoning_output_tokens")),
            )
            .map_err(SessionError::Value)?,
            total_tokens: BigInt::from(0_u8),
        });
    }
    let Some(mut last) = last else {
        return Err(SessionError::Value(format!(
            "no token_count event found in {}",
            session_file.display()
        )));
    };
    last.total_tokens = last_total_tokens
        .expect("token total accompanies every counted token event")
        .map_err(SessionError::Value)?;
    Ok(TokenFootprint {
        session_file: session_file.to_path_buf(),
        input_tokens: last.input_tokens,
        cached_input_tokens: last.cached_input_tokens,
        output_tokens: last.output_tokens,
        reasoning_output_tokens: last.reasoning_output_tokens,
        total_tokens: last.total_tokens,
        token_event_count,
    })
}

struct TokenUsage {
    input_tokens: BigInt,
    cached_input_tokens: BigInt,
    output_tokens: BigInt,
    reasoning_output_tokens: BigInt,
    total_tokens: BigInt,
}

fn object_member<'a>(value: &'a JsonValue, key: &str) -> Option<&'a JsonValue> {
    let JsonValue::Object(object) = value else {
        return None;
    };
    object
        .0
        .iter()
        .find_map(|(candidate, value)| candidate.equals_text(key).then_some(value))
}

fn string_equals(value: &JsonValue, expected: &str) -> bool {
    matches!(value, JsonValue::String(value) if value.equals_text(expected))
}

fn token_int(value: Option<&JsonValue>) -> Result<BigInt, String> {
    match value {
        Some(JsonValue::Bool(value)) => Ok(BigInt::from(u8::from(*value))),
        Some(JsonValue::Number(JsonNumber::Integer(value))) => value
            .parse()
            .map_err(|_| "invalid integer token usage value".to_owned()),
        Some(JsonValue::Number(JsonNumber::Float(value))) => {
            float_to_integer(*value).ok_or_else(|| {
                "cannot convert non-finite float token usage value to integer".to_owned()
            })
        }
        _ => Ok(BigInt::from(0_u8)),
    }
}

fn nonnegative_json_integer(value: Option<&JsonValue>) -> Result<BigInt, String> {
    let Some(JsonValue::Number(JsonNumber::Integer(value))) = value else {
        return Err("total_tokens must be a non-negative JSON integer".to_owned());
    };
    let parsed = value
        .parse::<BigInt>()
        .map_err(|_| "total_tokens must be a non-negative JSON integer".to_owned())?;
    if parsed < BigInt::from(0_u8) {
        return Err("total_tokens must be a non-negative JSON integer".to_owned());
    }
    Ok(parsed)
}

fn float_to_integer(value: f64) -> Option<BigInt> {
    if !value.is_finite() {
        return None;
    }
    let bits = value.to_bits();
    let negative = bits >> 63 != 0;
    let exponent_bits = ((bits >> 52) & 0x7ff) as i32;
    let fraction = bits & ((1_u64 << 52) - 1);
    let (significand, shift) = if exponent_bits == 0 {
        (fraction, -1074)
    } else {
        ((1_u64 << 52) | fraction, exponent_bits - 1023 - 52)
    };
    if significand == 0 {
        return Some(BigInt::from(0_u8));
    }
    let integer = if shift < 0 {
        let right_shift = (-shift) as u32;
        if right_shift >= u64::BITS {
            BigInt::from(0_u8)
        } else {
            BigInt::from(significand >> right_shift)
        }
    } else {
        BigInt::from(significand) << shift as usize
    };
    Some(if negative { -integer } else { integer })
}

fn ratio(candidate: &BigInt, baseline: &BigInt) -> Result<f64, String> {
    if baseline <= &BigInt::from(0_u8) {
        return Err("baseline total_tokens must be greater than zero".to_owned());
    }
    python_cli_integer::true_divide(candidate, baseline)
}

// Python converts the integer day count to a float when computing the mtime cutoff.
fn integer_seconds_to_f64(value: &BigInt) -> f64 {
    value.to_string().parse().unwrap_or_else(|_| {
        if value < &BigInt::from(0_u8) {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        }
    })
}

fn comparison_status(value: f64) -> &'static str {
    if value <= TARGET_RATIO {
        "pass"
    } else {
        "fail"
    }
}

fn fixed(value: f64) -> String {
    rustpython_literal::float::format_fixed(3, value, FloatFormatCase::Lower, false)
}

fn render_report(
    baseline: &TokenFootprint,
    candidate: &TokenFootprint,
    value: f64,
    status: &str,
) -> String {
    let lines = [
        "# Codex Token Footprint Comparison".to_owned(),
        "<!--".to_owned(),
        "@dependency-start".to_owned(),
        "responsibility Records Codex token footprint comparison evidence.".to_owned(),
        format!("upstream implementation {REPORT_OWNER} generates this report"),
        "@dependency-end".to_owned(),
        "-->".to_owned(),
        "".to_owned(),
        "## Summary".to_owned(),
        "".to_owned(),
        format!("- comparison_status: {status}"),
        format!("- baseline_total_tokens: {}", baseline.total_tokens),
        format!("- candidate_total_tokens: {}", candidate.total_tokens),
        format!("- token_ratio: {}", fixed(value)),
        format!("- target_ratio: {}", fixed(TARGET_RATIO)),
        "".to_owned(),
        "## Sessions".to_owned(),
        "".to_owned(),
        "| Label | Session File | input | cached input | output | reasoning output | total |"
            .to_owned(),
        "| ----- | ------------ | ----- | ------------ | ------ | ---------------- | ----- |"
            .to_owned(),
        row("baseline", baseline),
        row("candidate", candidate),
        "".to_owned(),
        "## Machine Status".to_owned(),
        "".to_owned(),
        format!("- TOKEN_FOOTPRINT_COMPARISON={status}"),
        format!("- TOKEN_FOOTPRINT_RATIO={}", fixed(value)),
        format!("- TOKEN_FOOTPRINT_TARGET={}", fixed(TARGET_RATIO)),
        "".to_owned(),
    ];
    lines.join("\n")
}

fn row(label: &str, footprint: &TokenFootprint) -> String {
    format!(
        "| {label} | {} | {} | {} | {} | {} | {} |",
        footprint.session_file.display(),
        footprint.input_tokens,
        footprint.cached_input_tokens,
        footprint.output_tokens,
        footprint.reasoning_output_tokens,
        footprint.total_tokens
    )
}

fn comparison_status_text(
    baseline: &TokenFootprint,
    candidate: &TokenFootprint,
    value: f64,
    status: &str,
) -> String {
    format!(
        "TOKEN_FOOTPRINT_COMPARISON={status}\nTOKEN_FOOTPRINT_BASELINE_TOTAL={}\nTOKEN_FOOTPRINT_CANDIDATE_TOTAL={}\nTOKEN_FOOTPRINT_RATIO={}\nTOKEN_FOOTPRINT_TARGET={}\nTOKEN_FOOTPRINT_BELOW_TARGET={}\nNEXT_ACTION={}\n",
        baseline.total_tokens,
        candidate.total_tokens,
        fixed(value),
        fixed(TARGET_RATIO),
        if value <= TARGET_RATIO { "yes" } else { "no" },
        if status == "pass" {
            "record_token_efficiency_evidence"
        } else {
            "reduce_token_footprint"
        }
    )
}

fn session_glob_paths(
    patterns: &[String],
    recent_days: Option<&BigInt>,
) -> Result<Vec<PathBuf>, String> {
    let mut unique_paths = BTreeMap::<String, PathBuf>::new();
    for pattern in patterns {
        let matches = python_glob_paths(pattern)?;
        for path in matches {
            if !fs::metadata(&path).is_ok_and(|metadata| metadata.is_file()) {
                continue;
            }
            let resolved = resolve_non_strict(&path)?;
            let key = path_posix(&resolved);
            let key = if cfg!(windows) {
                key.to_lowercase()
            } else {
                key
            };
            unique_paths.entry(key).or_insert(resolved);
        }
    }
    let mut paths = unique_paths.into_values().collect::<Vec<_>>();
    paths.sort_by_key(|path| path_posix(path));
    if let Some(recent_days) = recent_days {
        let days = if recent_days < &BigInt::from(0_u8) {
            BigInt::from(0_u8)
        } else {
            recent_days.clone()
        };
        let seconds = days * BigInt::from(SECONDS_PER_DAY);
        let seconds = integer_seconds_to_f64(&seconds);
        if !seconds.is_finite() {
            return Err("int too large to convert to float".to_owned());
        }
        let cutoff = unix_time_seconds()? - seconds;
        let mut recent = Vec::with_capacity(paths.len());
        for path in paths {
            let metadata = fs::metadata(&path)
                .map_err(|error| format!("cannot stat {}: {error}", path.display()))?;
            let modified = metadata
                .modified()
                .map_err(|error| format!("cannot stat {}: {error}", path.display()))?;
            if system_time_seconds(modified) >= cutoff {
                recent.push(path);
            }
        }
        paths = recent;
    }
    Ok(paths)
}

fn read_session_globs(
    patterns: &[String],
    recent_days: Option<&BigInt>,
) -> Result<SessionCollection, String> {
    let mut footprints = Vec::new();
    let mut excluded_count = 0;
    let paths = session_glob_paths(patterns, recent_days)?;
    if paths.is_empty() {
        return Err("no session files matched --session-glob".to_owned());
    }
    for path in paths {
        match parse_token_usage(&path) {
            Ok(footprint) => footprints.push(footprint),
            Err(SessionError::Value(_)) => excluded_count += 1,
            Err(SessionError::Io(error)) => return Err(error),
        }
    }
    Ok(SessionCollection {
        footprints,
        excluded_count,
    })
}

fn path_posix(path: &Path) -> String {
    let value = path.to_string_lossy();
    if cfg!(windows) {
        value.replace('\\', "/")
    } else {
        value.into_owned()
    }
}

fn unix_time_seconds() -> Result<f64, String> {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(duration) => Ok(duration.as_secs() as f64 + f64::from(duration.subsec_nanos()) / 1e9),
        Err(error) => {
            let duration = error.duration();
            Ok(-(duration.as_secs() as f64 + f64::from(duration.subsec_nanos()) / 1e9))
        }
    }
}

fn system_time_seconds(value: SystemTime) -> f64 {
    match value.duration_since(UNIX_EPOCH) {
        Ok(duration) => duration.as_secs() as f64 + f64::from(duration.subsec_nanos()) / 1e9,
        Err(error) => {
            let duration = error.duration();
            -(duration.as_secs() as f64 + f64::from(duration.subsec_nanos()) / 1e9)
        }
    }
}

fn moving_average(values: &[BigInt], window: &BigInt) -> Result<Vec<f64>, String> {
    let width = if window <= &BigInt::from(1_u8) {
        1
    } else {
        window
            .to_string()
            .parse::<usize>()
            .unwrap_or(usize::MAX)
            .min(values.len())
            .max(1)
    };
    let mut averages = Vec::with_capacity(values.len());
    for index in 0..values.len() {
        let start = index.saturating_add(1).saturating_sub(width);
        let sum = values[start..=index]
            .iter()
            .fold(BigInt::from(0_u8), |sum, value| sum + value);
        averages.push(python_cli_integer::true_divide(
            &sum,
            &BigInt::from(index + 1 - start),
        )?);
    }
    Ok(averages)
}

fn token_total(footprints: &[TokenFootprint]) -> BigInt {
    footprints
        .iter()
        .fold(BigInt::from(0_u8), |sum, value| sum + &value.total_tokens)
}

fn token_event_total(footprints: &[TokenFootprint]) -> BigInt {
    footprints.iter().fold(BigInt::from(0_u8), |sum, value| {
        sum + &value.token_event_count
    })
}

fn tokens_per_event(footprints: &[TokenFootprint]) -> Result<f64, String> {
    let events = token_event_total(footprints);
    if events <= BigInt::from(0_u8) {
        return Ok(0.0);
    }
    python_cli_integer::true_divide(&token_total(footprints), &events)
}

fn latest_moving_average(footprints: &[TokenFootprint], window: &BigInt) -> Result<f64, String> {
    let values = footprints
        .iter()
        .map(|footprint| footprint.total_tokens.clone())
        .collect::<Vec<_>>();
    moving_average(&values, window)?
        .last()
        .copied()
        .ok_or_else(|| "no token footprints available for moving average".to_owned())
}

fn render_summary_report(
    footprints: &[TokenFootprint],
    excluded_count: usize,
    window: &BigInt,
    recent_days: Option<&BigInt>,
) -> Result<String, String> {
    let values = footprints
        .iter()
        .map(|footprint| footprint.total_tokens.clone())
        .collect::<Vec<_>>();
    let averages = moving_average(&values, window)?;
    let event_total = token_event_total(footprints);
    let total = token_total(footprints);
    let average_per_event = tokens_per_event(footprints)?;
    let latest_average = latest_moving_average(footprints, window)?;
    let recent_days_text = recent_days.map_or_else(|| "all".to_owned(), ToString::to_string);
    let effective_window = effective_window(window);
    let summary_status = if excluded_count == 0 {
        "present"
    } else {
        "partial"
    };
    let machine_status = if excluded_count == 0 {
        "pass"
    } else {
        "partial"
    };
    let mut lines = vec![
        "# Codex Token Usage Summary".to_owned(),
        "<!--".to_owned(),
        "@dependency-start".to_owned(),
        "responsibility Records Codex token usage moving-average evidence.".to_owned(),
        format!("upstream implementation {REPORT_OWNER} generates this report"),
        "@dependency-end".to_owned(),
        "-->".to_owned(),
        "".to_owned(),
        "## Summary".to_owned(),
        "".to_owned(),
        format!("- token_usage_summary_status: {summary_status}"),
        if excluded_count == 0 {
            format!("- token_session_count: {}", footprints.len())
        } else {
            format!("- token_session_count: {0}\n- token_valid_session_count: {0}\n- token_excluded_session_count: {excluded_count}", footprints.len())
        },
        format!("- token_event_count: {event_total}"),
        format!("- total_tokens: {total}"),
        format!("- recent_days: {recent_days_text}"),
        format!("- average_tokens_per_event: {}", fixed(average_per_event)),
        format!("- moving_average_window: {effective_window}"),
        format!("- latest_moving_average_total_tokens: {}", fixed(latest_average)),
        "".to_owned(),
        "## Sessions".to_owned(),
        "".to_owned(),
        "| Session File | token events | input | cached input | output | reasoning output | total | moving average total |".to_owned(),
        "| ------------ | ------------ | ----- | ------------ | ------ | ---------------- | ----- | -------------------- |".to_owned(),
    ];
    for (footprint, average) in footprints.iter().zip(averages) {
        lines.push(format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} |",
            footprint.session_file.display(),
            footprint.token_event_count,
            footprint.input_tokens,
            footprint.cached_input_tokens,
            footprint.output_tokens,
            footprint.reasoning_output_tokens,
            footprint.total_tokens,
            fixed(average)
        ));
    }
    lines.extend([
        "".to_owned(),
        "## Machine Status".to_owned(),
        "".to_owned(),
        format!("- TOKEN_USAGE_SUMMARY={machine_status}"),
        format!("- TOKEN_USAGE_SESSION_COUNT={}", footprints.len()),
        format!("- TOKEN_USAGE_TOKEN_EVENT_COUNT={event_total}"),
        format!("- TOKEN_USAGE_TOTAL_TOKENS={total}"),
        format!("- TOKEN_USAGE_RECENT_DAYS={recent_days_text}"),
        format!(
            "- TOKEN_USAGE_AVERAGE_TOKENS_PER_EVENT={}",
            fixed(average_per_event)
        ),
        format!("- TOKEN_USAGE_MOVING_AVERAGE_WINDOW={effective_window}"),
        format!(
            "- TOKEN_USAGE_LATEST_MOVING_AVERAGE_TOTAL={}",
            fixed(latest_average)
        ),
        "".to_owned(),
    ]);
    if excluded_count > 0 {
        lines.push(format!(
            "- TOKEN_USAGE_VALID_SESSION_COUNT={}",
            footprints.len()
        ));
        lines.push(format!(
            "- TOKEN_USAGE_EXCLUDED_SESSION_COUNT={excluded_count}"
        ));
        lines.push(String::new());
    }
    Ok(lines.join("\n"))
}

fn summary_status_text(
    footprints: &[TokenFootprint],
    excluded_count: usize,
    window: &BigInt,
    recent_days: Option<&BigInt>,
) -> Result<String, String> {
    let event_total = token_event_total(footprints);
    let total = token_total(footprints);
    let recent_days_text = recent_days.map_or_else(|| "all".to_owned(), ToString::to_string);
    let effective_window = effective_window(window);
    let average_per_event = fixed(tokens_per_event(footprints)?);
    let latest_average = fixed(latest_moving_average(footprints, window)?);
    let status = if excluded_count == 0 {
        "pass"
    } else {
        "partial"
    };
    let next_action = if excluded_count == 0 {
        "record_token_usage_summary"
    } else {
        "inspect_excluded_session_evidence"
    };
    Ok(format!(
        "TOKEN_USAGE_SUMMARY={status}\nTOKEN_USAGE_SESSION_COUNT={}\nTOKEN_USAGE_TOKEN_EVENT_COUNT={event_total}\nTOKEN_USAGE_TOTAL_TOKENS={total}\nTOKEN_USAGE_RECENT_DAYS={recent_days_text}\nTOKEN_USAGE_AVERAGE_TOKENS_PER_EVENT={average_per_event}\nTOKEN_USAGE_MOVING_AVERAGE_WINDOW={effective_window}\nTOKEN_USAGE_LATEST_MOVING_AVERAGE_TOTAL={latest_average}\nNEXT_ACTION={next_action}\n",
        footprints.len()
    ))
}

fn unmeasured_summary_report(excluded_count: usize) -> String {
    format!(
        "# Codex Token Usage Summary\n\n## Summary\n\n- token_usage_summary_status: unmeasured\n- token_session_count: 0\n- token_valid_session_count: 0\n- token_excluded_session_count: {excluded_count}\n\n## Machine Status\n\n- TOKEN_USAGE_SUMMARY=unmeasured\n- TOKEN_USAGE_SESSION_COUNT=0\n- TOKEN_USAGE_VALID_SESSION_COUNT=0\n- TOKEN_USAGE_EXCLUDED_SESSION_COUNT={excluded_count}\n- NEXT_ACTION=inspect_excluded_session_evidence\n"
    )
}

fn write_report(path: &Path, report: &str) -> Result<(), String> {
    fs::write(path, report).map_err(|error| error.to_string())
}

fn prepare_report_parent(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        let parent = if parent.as_os_str().is_empty() {
            Path::new(".")
        } else {
            parent
        };
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn effective_window(window: &BigInt) -> BigInt {
    window.clone().max(BigInt::from(1_u8))
}

#[cfg(test)]
mod exact_ratio_status_tests {
    use super::{comparison_status, python_cli_integer, BigInt};
    use serde_json::Value;

    const PYTHON_ORACLE: &str =
        include_str!("../../../../../tests/fixtures/python_integer_division/python_golden.json");

    #[test]
    fn comparison_status_uses_the_cpython_rounded_ratio_at_the_half_threshold() {
        let oracle: Value = serde_json::from_str(PYTHON_ORACLE).expect("CPython oracle parses");
        let cases = oracle["cases"]
            .as_array()
            .expect("oracle cases are an array");
        for (name, expected_status, expected_bits) in [
            ("threshold-round-to-half", "pass", "3fe0000000000000"),
            ("threshold-next-float", "fail", "3fe0000000000001"),
        ] {
            let case = cases
                .iter()
                .find(|case| case["name"].as_str() == Some(name))
                .unwrap_or_else(|| panic!("missing CPython oracle case: {name}"));
            let numerator = case["numerator"]
                .as_str()
                .expect("numerator is decimal text")
                .parse::<BigInt>()
                .expect("numerator parses");
            let denominator = case["denominator"]
                .as_str()
                .expect("denominator is decimal text")
                .parse::<BigInt>()
                .expect("denominator parses");
            let ratio = python_cli_integer::true_divide(&numerator, &denominator)
                .unwrap_or_else(|error| panic!("{name}: {error}"));
            let expected_bits =
                u64::from_str_radix(expected_bits, 16).expect("expected bits are hexadecimal");
            assert_eq!(ratio.to_bits(), expected_bits, "{name}");
            assert_eq!(comparison_status(ratio), expected_status, "{name}");
        }
    }

    #[test]
    fn report_float_precision_matches_all_finite_cpython_oracle_cases() {
        let oracle: Value = serde_json::from_str(PYTHON_ORACLE).expect("CPython oracle parses");
        let cases = oracle["cases"]
            .as_array()
            .expect("oracle cases are an array");
        for case in cases {
            let Some(expected_fixed) = case["fixed_3"].as_str() else {
                continue;
            };
            let name = case["name"].as_str().expect("case name is text");
            let numerator = case["numerator"]
                .as_str()
                .expect("numerator is decimal text")
                .parse::<BigInt>()
                .expect("numerator parses");
            let denominator = case["denominator"]
                .as_str()
                .expect("denominator is decimal text")
                .parse::<BigInt>()
                .expect("denominator parses");
            let value = python_cli_integer::true_divide(&numerator, &denominator)
                .unwrap_or_else(|error| panic!("{name}: {error}"));
            assert_eq!(super::fixed(value), expected_fixed, "{name}");
        }
    }
}

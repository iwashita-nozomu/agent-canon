// @dependency-start
// contract test
// responsibility Covers document projection, archive path safety and transactional output.
// upstream implementation ../Cargo.toml selects the safe XML provider candidate
// upstream implementation ../src/extract_docx.rs owns the public CLI and extraction transaction
// downstream design ../../../../../documents/tools/extract_docx.md documents the bundle contract
// @dependency-end

use agent_canon::extract_docx::extract_markdown;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, Output};

fn heading_document(style: &str) -> String {
    format!(
        r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:pPr><w:pStyle w:val="{style}"/></w:pPr><w:r><w:t>Section</w:t></w:r></w:p></w:body></w:document>"#
    )
}

#[test]
fn product_heading_suffix_matches_python_unicode_digit_then_int_behavior() {
    for suffix in ["٢", "２"] {
        let xml = heading_document(&format!("Heading{suffix}"));
        let markdown = extract_markdown(xml.as_bytes(), "reference.docx").unwrap();
        assert!(
            markdown.contains("## Section"),
            "suffix={suffix:?}: {markdown}"
        );
    }

    let superscript = heading_document("Heading²");
    assert_eq!(
        extract_markdown(superscript.as_bytes(), "reference.docx").unwrap_err(),
        "invalid literal for int() with base 10: '²'"
    );

    let fraction = heading_document("Heading½");
    let markdown = extract_markdown(fraction.as_bytes(), "reference.docx").unwrap();
    assert!(markdown.contains("# Section"), "{markdown}");

    let multiple_properties = r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:pPr><w:rPr/></w:pPr><w:pPr><w:pStyle w:val="Heading２"/></w:pPr><w:r><w:t>Section</w:t></w:r></w:p></w:body></w:document>"#;
    let markdown = extract_markdown(multiple_properties.as_bytes(), "reference.docx").unwrap();
    assert!(markdown.contains("## Section"), "{markdown}");
}

#[test]
fn product_projection_walks_and_drops_deep_xml_iteratively() {
    let depth = 10_000;
    let mut xml = String::from(
        "<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\">",
    );
    for _ in 0..depth {
        xml.push_str("<x>");
    }
    xml.push_str("<w:body><w:p>");
    for _ in 0..depth {
        xml.push_str("<x>");
    }
    xml.push_str("<w:t>Deep</w:t>");
    for _ in 0..depth {
        xml.push_str("</x>");
    }
    xml.push_str("</w:p></w:body>");
    for _ in 0..depth {
        xml.push_str("</x>");
    }
    xml.push_str("</w:document>");

    let markdown = extract_markdown(xml.as_bytes(), "reference.docx").unwrap();
    assert!(markdown.contains("\nDeep\n"), "{markdown}");
}

const WORD_XML: &str = r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:m="http://schemas.openxmlformats.org/officeDocument/2006/math">
<w:body><w:p><w:r><w:t>Peak-cut control</w:t></w:r></w:p>
<w:p><m:oMath><m:r><m:t>L_t=C_t-x_t</m:t></m:r></m:oMath></w:p>
<w:tbl>
<w:tr><w:tc><w:p><w:r><w:t>site</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>reduction</w:t></w:r></w:p></w:tc></w:tr>
<w:tr><w:tc><w:p><w:r><w:t>school</w:t></w:r></w:p></w:tc><w:tc><w:p><w:r><w:t>60%</w:t></w:r></w:p></w:tc></w:tr>
</w:tbl></w:body></w:document>"#;

fn extract_cli(source: &Path, bundle: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_agent-canon"))
        .arg("extract-docx")
        .arg(source)
        .arg("--output-dir")
        .arg(bundle)
        .output()
        .unwrap()
}

fn relative_files(root: &Path) -> BTreeSet<String> {
    fn visit(root: &Path, dir: &Path, paths: &mut BTreeSet<String>) {
        for child in fs::read_dir(dir).unwrap() {
            let child = child.unwrap();
            let path = child.path();
            if child.file_type().unwrap().is_dir() {
                visit(root, &path, paths);
            } else {
                let relative = path.strip_prefix(root).unwrap();
                paths.insert(
                    relative
                        .components()
                        .map(|part| part.as_os_str().to_str().unwrap())
                        .collect::<Vec<_>>()
                        .join("/"),
                );
            }
        }
    }
    let mut paths = BTreeSet::new();
    visit(root, root, &mut paths);
    paths
}

fn staging_names(bundle: &Path) -> BTreeSet<String> {
    let prefix = format!(
        ".{}.extract-",
        bundle.file_name().unwrap().to_str().unwrap()
    );
    fs::read_dir(bundle.parent().unwrap())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.starts_with(&prefix))
        .collect()
}

fn manifest(bundle: &Path) -> Value {
    serde_json::from_slice(&fs::read(bundle.join("manifest.json")).unwrap()).unwrap()
}

fn assert_raw_members(bundle: &Path, manifest: &Value) {
    let raw_dir = bundle.join("raw");
    let mut paths = BTreeSet::new();
    for member in manifest["zip_members"].as_array().unwrap() {
        if member["directory"].as_bool().unwrap() {
            continue;
        }
        let name = member["name"].as_str().unwrap();
        assert!(paths.insert(name.to_owned()), "duplicate path: {name}");
        let bytes = fs::read(raw_dir.join(name)).unwrap();
        assert_eq!(member["size_bytes"], bytes.len(), "{name}");
        assert_eq!(
            member["sha256"],
            format!("{:x}", Sha256::digest(&bytes)),
            "{name}"
        );
    }
    assert_eq!(relative_files(&raw_dir), paths);
}

fn write_docx(source: &Path, xml: &str, extra: &[&str], with_symlink: bool) {
    let mut zip = zip::ZipWriter::new(fs::File::create(source).unwrap());
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, bytes) in [
        ("[Content_Types].xml", b"<Types/>".as_slice()),
        ("word/document.xml", xml.as_bytes()),
        ("word/media/image1.emf", b"fake-emf".as_slice()),
    ]
    .into_iter()
    .chain(extra.iter().map(|name| (*name, b"extra".as_slice())))
    {
        zip.start_file(name, options).unwrap();
        zip.write_all(bytes).unwrap();
    }
    if with_symlink {
        zip.add_symlink("word/media/link", "image1.emf", options)
            .unwrap();
    }
    zip.finish().unwrap();
}

fn assert_rejected(output: Output, diagnostic: &str, bundle: &Path) {
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(stderr.contains(diagnostic), "{stderr}");
    assert!(staging_names(bundle).is_empty());
}

#[test]
fn archive_preflight_rejects_unsafe_or_colliding_member_paths() {
    for (extras, with_symlink, diagnostic) in [
        (&["../escape.txt"][..], false, "unsafe ZIP member path"),
        (&["/escape.txt"][..], false, "unsafe ZIP member path"),
        (&[r"C:\escape.txt"][..], false, "unsafe ZIP member path"),
        (
            &[r"word\document.xml"][..],
            false,
            "duplicate ZIP member identity",
        ),
        (
            &["WORD/document.xml"][..],
            false,
            "duplicate ZIP member identity",
        ),
        (
            &["Assets/a.bin", "assets/b.bin"][..],
            false,
            "duplicate ZIP path-prefix identity",
        ),
        (
            &["conflict", "conflict/child.txt"][..],
            false,
            "ZIP member path topology conflict",
        ),
        (&[][..], true, "symlink ZIP member is not allowed"),
    ] {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("input.docx");
        let bundle = root.path().join("bundle");
        write_docx(&source, WORD_XML, extras, with_symlink);
        assert_rejected(extract_cli(&source, &bundle), diagnostic, &bundle);
        assert!(!bundle.exists(), "{extras:?}");
    }
}

#[test]
fn verified_searchable_bundle_can_publish_to_absent_or_empty_destination() {
    for initially_present in [false, true] {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("発表原稿.docx");
        let bundle = root.path().join("bundle");
        if initially_present {
            fs::create_dir(&bundle).unwrap();
        }
        // CP437 and mixed UTF-8 flags are exercised by the frozen archive above.
        write_docx(&source, WORD_XML, &["assets/name\0.bin"], false);
        let output = extract_cli(&source, &bundle);
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );

        let markdown = fs::read_to_string(bundle.join("extracted.md")).unwrap();
        for text in ["Peak-cut control", "L_t=C_t-x_t", "| school | 60% |"] {
            assert!(markdown.contains(text), "{markdown}");
        }
        assert_eq!(
            fs::read(bundle.join("raw/word/media/image1.emf")).unwrap(),
            b"fake-emf"
        );
        assert_eq!(fs::read(bundle.join("raw/assets/name")).unwrap(), b"extra");
        let input = fs::read(&source).unwrap();
        let source_name = source.file_name().unwrap().to_str().unwrap();
        assert_eq!(
            fs::read(bundle.join("source").join(source_name)).unwrap(),
            input
        );
        let manifest = manifest(&bundle);
        assert_eq!(manifest["schema_version"], 1);
        assert_eq!(manifest["source"]["name"], source_name);
        assert_eq!(manifest["source"]["size_bytes"], input.len());
        assert_eq!(
            manifest["source"]["sha256"],
            format!("{:x}", Sha256::digest(&input))
        );
        assert_eq!(manifest["outputs"]["extracted_markdown"], "extracted.md");
        assert_raw_members(&bundle, &manifest);
        assert!(staging_names(&bundle).is_empty());
    }
}

#[test]
fn transaction_keeps_existing_content_and_discards_failed_xml_projection() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("input.docx");
    let bundle = root.path().join("bundle");
    write_docx(&source, "<w:document", &[], false);
    for initially_present in [false, true] {
        if initially_present {
            fs::create_dir(&bundle).unwrap();
        }
        assert_rejected(
            extract_cli(&source, &bundle),
            "word/document.xml is not valid XML",
            &bundle,
        );
        assert_eq!(bundle.is_dir(), initially_present);
        if initially_present {
            assert!(fs::read_dir(&bundle).unwrap().next().is_none());
        }
    }
    write_docx(&source, WORD_XML, &[], false);
    fs::write(bundle.join("keep.txt"), b"keep").unwrap();
    assert_rejected(
        extract_cli(&source, &bundle),
        "output directory is not empty",
        &bundle,
    );
    assert_eq!(fs::read(bundle.join("keep.txt")).unwrap(), b"keep");
    assert_eq!(
        relative_files(&bundle),
        BTreeSet::from(["keep.txt".to_owned()])
    );
}

#[cfg(any(unix, windows))]
#[test]
fn transaction_rejects_output_symlink_without_touching_target() {
    let root = tempfile::tempdir().unwrap();
    let source = root.path().join("input.docx");
    let bundle = root.path().join("bundle");
    let target = root.path().join("target");
    write_docx(&source, WORD_XML, &[], false);
    fs::create_dir(&target).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&target, &bundle).unwrap();
    #[cfg(windows)]
    if let Err(error) = std::os::windows::fs::symlink_dir(&target, &bundle) {
        // Windows may require an additional privilege to create directory symlinks.
        assert_eq!(error.raw_os_error(), Some(1314), "{error}");
        return;
    }
    assert_rejected(
        extract_cli(&source, &bundle),
        "output directory must not be a symlink",
        &bundle,
    );
    assert!(fs::symlink_metadata(&bundle)
        .unwrap()
        .file_type()
        .is_symlink());
    assert!(fs::read_dir(&target).unwrap().next().is_none());
}

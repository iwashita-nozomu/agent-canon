// @dependency-start
// contract implementation
// responsibility Reads selected canonical Skill bodies in bounded UTF-8 chunks and reports exact file EOF.
// upstream design ../../../../../agents/skills/agent-orchestration.md owner-first Skill reading
// upstream design ../../../../../agents/canonical/CODEX_WORKFLOW.md bounded Skill reads
// downstream implementation ../../../../mcp/skill-distribution/src/source.rs reads snapshot-owned UTF-8 chunks
// @dependency-end
//! Read selected Skill sections or canonical bodies through bounded UTF-8 chunks.

use serde::Serialize;
use serde_json::Value;
use std::error::Error;
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

pub const DEFAULT_MAX_BYTES: i128 = 4_096;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SkillDocumentError {
    pub code: &'static str,
    pub detail: String,
}

impl SkillDocumentError {
    fn new(code: &'static str, detail: impl Into<String>) -> Self {
        Self {
            code,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for SkillDocumentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.detail.is_empty() {
            formatter.write_str(self.code)
        } else {
            write!(formatter, "{}:{}", self.code, self.detail)
        }
    }
}

impl Error for SkillDocumentError {}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Heading {
    pub heading: String,
    pub title: String,
    pub level: usize,
    pub line: usize,
    pub byte_start: usize,
    pub byte_end: usize,
    pub section_end: usize,
}

impl Heading {
    pub fn as_json(&self) -> Value {
        serde_json::to_value(self).expect("Heading is JSON serializable")
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DocumentChunk {
    pub path: String,
    pub heading: Option<String>,
    pub line_start: Option<usize>,
    pub line_end: Option<usize>,
    pub byte_start: usize,
    pub byte_end: usize,
    pub next_offset: usize,
    pub section_eof: bool,
    pub file_eof: bool,
    pub text: String,
}

impl DocumentChunk {
    pub fn as_json(&self) -> Value {
        serde_json::to_value(self).expect("DocumentChunk is JSON serializable")
    }
}

#[derive(Debug)]
struct Line {
    start: usize,
    end: usize,
}

pub struct SkillDocumentReader {
    path: PathBuf,
    data: Vec<u8>,
    lines: Vec<Line>,
    headings: Vec<Heading>,
}

impl SkillDocumentReader {
    pub fn new(path: impl AsRef<Path>) -> Result<Self, SkillDocumentError> {
        let path = path.as_ref().to_path_buf();
        let data = fs::read(&path)
            .map_err(|_| SkillDocumentError::new("read_failed", path_as_posix(&path)))?;
        Self::from_bytes(path, data)
    }

    pub fn from_bytes(
        path: impl Into<PathBuf>,
        data: impl Into<Vec<u8>>,
    ) -> Result<Self, SkillDocumentError> {
        let path = path.into();
        let data = data.into();
        let lines = line_table(&data)?;
        let headings = index_headings(&data, &lines, data.len());
        Ok(Self {
            path,
            data,
            lines,
            headings,
        })
    }

    pub fn find_heading(&self, requested: &str) -> Result<&Heading, SkillDocumentError> {
        let value = requested.trim();
        let mut exact = self.headings.iter().filter(|item| item.heading == value);
        if let Some(heading) = exact.next() {
            return if exact.next().is_some() {
                Err(SkillDocumentError::new("heading_ambiguous", value))
            } else {
                Ok(heading)
            };
        }
        let mut titles = self.headings.iter().filter(|item| item.title == value);
        if let Some(heading) = titles.next() {
            return if titles.next().is_some() {
                Err(SkillDocumentError::new("heading_ambiguous", value))
            } else {
                Ok(heading)
            };
        }
        Err(SkillDocumentError::new("heading_not_found", value))
    }

    pub fn index(&self) -> &[Heading] {
        &self.headings
    }

    pub fn bytes(&self) -> &[u8] {
        &self.data
    }

    pub fn chunk(
        &self,
        heading: Option<&str>,
        offset: i128,
        max_bytes: i128,
    ) -> Result<DocumentChunk, SkillDocumentError> {
        validate_max_bytes(max_bytes)?;
        let selected = heading.map(|value| self.find_heading(value)).transpose()?;
        self.chunk_validated(selected, offset, max_bytes)
    }

    fn chunk_validated(
        &self,
        selected: Option<&Heading>,
        offset: i128,
        max_bytes: i128,
    ) -> Result<DocumentChunk, SkillDocumentError> {
        let section_start = selected.map_or(0, |item| item.byte_start);
        let section_end = selected.map_or(self.data.len(), |item| item.section_end);
        let effective_offset = if offset == 0 {
            section_start as i128
        } else {
            offset
        };
        if effective_offset < section_start as i128 || effective_offset > section_end as i128 {
            return Err(SkillDocumentError::new(
                "offset_out_of_section",
                effective_offset.to_string(),
            ));
        }
        if effective_offset == section_end as i128 {
            return Err(SkillDocumentError::new(
                "offset_at_eof",
                effective_offset.to_string(),
            ));
        }

        let start = effective_offset as usize;
        let max_bytes_value = max_bytes;
        let max_bytes = usize::try_from(max_bytes_value).unwrap_or(usize::MAX);
        let mut end = start + max_bytes.min(section_end - start);
        let text = loop {
            if end <= start {
                break None;
            }
            match std::str::from_utf8(&self.data[start..end]) {
                Ok(text) => break Some(text.to_owned()),
                Err(_) => end -= 1,
            }
        }
        .ok_or_else(|| {
            SkillDocumentError::new("max_bytes_splits_utf8", max_bytes_value.to_string())
        })?;

        let line_start = if self.lines.is_empty() {
            None
        } else {
            Some(self.lines.partition_point(|line| line.start <= start))
        };
        let line_end = if self.lines.is_empty() {
            None
        } else {
            Some(self.lines.partition_point(|line| line.start < end))
        };

        Ok(DocumentChunk {
            path: path_as_posix(&self.path),
            heading: selected.map(|item| item.heading.clone()),
            line_start,
            line_end,
            byte_start: start,
            byte_end: end,
            next_offset: end,
            section_eof: end >= section_end,
            file_eof: end >= self.data.len(),
            text,
        })
    }

    pub fn read_section(
        &self,
        heading: &str,
        max_bytes: i128,
    ) -> Result<Vec<DocumentChunk>, SkillDocumentError> {
        let selected = self.find_heading(heading)?;
        validate_max_bytes(max_bytes)?;
        let section_start = selected.byte_start;
        let section_end = selected.section_end;
        let mut chunks = Vec::new();
        let mut offset = section_start as i128;
        while offset < section_end as i128 {
            let current = self.chunk_validated(Some(selected), offset, max_bytes)?;
            if current.next_offset <= offset as usize {
                return Err(SkillDocumentError::new(
                    "read_incomplete",
                    path_as_posix(&self.path),
                ));
            }
            offset = current.next_offset as i128;
            chunks.push(current);
        }
        Ok(chunks)
    }

    pub fn read_document(&self, max_bytes: i128) -> Result<String, SkillDocumentError> {
        validate_max_bytes(max_bytes)?;
        let mut document = String::with_capacity(self.data.len());
        let mut offset = 0i128;
        loop {
            let chunk = self.chunk_validated(None, offset, max_bytes)?;
            if chunk.byte_start as i128 != offset || chunk.next_offset as i128 <= offset {
                return Err(SkillDocumentError::new(
                    "read_incomplete",
                    path_as_posix(&self.path),
                ));
            }
            let file_eof = chunk.file_eof;
            let byte_end = chunk.byte_end;
            offset = chunk.next_offset as i128;
            document.push_str(&chunk.text);
            if file_eof {
                if byte_end != self.data.len() {
                    return Err(SkillDocumentError::new(
                        "read_incomplete",
                        path_as_posix(&self.path),
                    ));
                }
                return Ok(document);
            }
        }
    }
}

fn validate_max_bytes(max_bytes: i128) -> Result<(), SkillDocumentError> {
    if max_bytes <= 0 {
        Err(SkillDocumentError::new(
            "invalid_max_bytes",
            max_bytes.to_string(),
        ))
    } else {
        Ok(())
    }
}

fn path_as_posix(path: &Path) -> String {
    if path.as_os_str().is_empty() {
        return ".".to_owned();
    }
    let absolute = path.is_absolute();
    let components = path
        .components()
        .filter_map(|component| match component {
            std::path::Component::CurDir | std::path::Component::RootDir => None,
            _ => Some(component.as_os_str().to_string_lossy().into_owned()),
        })
        .collect::<Vec<_>>();
    if absolute {
        format!("/{}", components.join("/"))
    } else if components.is_empty() {
        ".".to_owned()
    } else {
        components.join("/")
    }
}

fn line_table(data: &[u8]) -> Result<Vec<Line>, SkillDocumentError> {
    let mut lines = Vec::new();
    let mut start = 0;
    let mut index = 0;
    while index < data.len() {
        let end = match data[index] {
            b'\n' => Some(index + 1),
            b'\r' if data.get(index + 1) == Some(&b'\n') => Some(index + 2),
            b'\r' => Some(index + 1),
            _ => None,
        };
        if let Some(end) = end {
            lines.push(line_from_bytes(data, start, end)?);
            start = end;
            index = end;
        } else {
            index += 1;
        }
    }
    if start < data.len() {
        lines.push(line_from_bytes(data, start, data.len())?);
    }
    Ok(lines)
}

fn line_from_bytes(data: &[u8], start: usize, end: usize) -> Result<Line, SkillDocumentError> {
    std::str::from_utf8(&data[start..end])
        .map_err(|_| SkillDocumentError::new("invalid_utf8", format!("byte={start}")))?;
    Ok(Line { start, end })
}

fn index_headings(data: &[u8], lines: &[Line], file_end: usize) -> Vec<Heading> {
    let mut headings = Vec::new();
    let mut fence: Option<char> = None;
    for (index, line) in lines.iter().enumerate() {
        let text =
            std::str::from_utf8(&data[line.start..line.end]).expect("line table validates UTF-8");
        let stripped = text.trim();
        if stripped.starts_with("```") || stripped.starts_with("~~~") {
            let marker = stripped.chars().next().expect("fence marker is nonempty");
            if fence.is_none() {
                fence = Some(marker);
            } else if fence == Some(marker) {
                fence = None;
            }
            continue;
        }
        if fence.is_some() {
            continue;
        }
        if let Some((heading, title, level)) = heading_from_line(text) {
            headings.push(Heading {
                heading,
                title,
                level,
                line: index + 1,
                byte_start: line.start,
                byte_end: line.end,
                section_end: file_end,
            });
        }
    }
    for index in 0..headings.len().saturating_sub(1) {
        headings[index].section_end = headings[index + 1].byte_start;
    }
    headings
}

fn heading_from_line(line: &str) -> Option<(String, String, usize)> {
    let line = line.trim_end_matches(['\r', '\n']);
    let leading_spaces = line.bytes().take_while(|byte| *byte == b' ').count();
    if leading_spaces > 3 {
        return None;
    }
    let tail = &line[leading_spaces..];
    let level = tail.bytes().take_while(|byte| *byte == b'#').count();
    if !(1..=6).contains(&level) {
        return None;
    }
    let rest = &tail[level..];
    let title_part = if rest.is_empty() {
        ""
    } else if rest.starts_with(' ') || rest.starts_with('\t') {
        rest.trim_start_matches([' ', '\t'])
    } else {
        return None;
    };
    let mut title = title_part.trim().to_owned();
    let without_trailing_whitespace = title.trim_end_matches([' ', '\t']);
    let trailing_hashes = without_trailing_whitespace
        .bytes()
        .rev()
        .take_while(|byte| *byte == b'#')
        .count();
    if trailing_hashes > 0 {
        let marker_start = without_trailing_whitespace.len() - trailing_hashes;
        let prefix = &without_trailing_whitespace[..marker_start];
        let separating_whitespace = prefix
            .bytes()
            .rev()
            .take_while(|byte| matches!(byte, b' ' | b'\t'))
            .count();
        if separating_whitespace > 0 {
            title = prefix[..prefix.len() - separating_whitespace]
                .trim_end()
                .to_owned();
        }
    }
    let heading = if title.is_empty() {
        "#".repeat(level)
    } else {
        format!("{} {title}", "#".repeat(level))
    };
    Some((heading, title, level))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_DIRECTORY: AtomicUsize = AtomicUsize::new(0);

    struct TestDirectory(PathBuf);

    impl TestDirectory {
        fn new() -> Self {
            loop {
                let path = std::env::temp_dir().join(format!(
                    "agent-canon-skill-reader-{}-{}",
                    std::process::id(),
                    NEXT_DIRECTORY.fetch_add(1, Ordering::Relaxed)
                ));
                match fs::create_dir(&path) {
                    Ok(()) => return Self(path),
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(error) => panic!("create fixture directory: {error}"),
                }
            }
        }

        fn write(&self, name: &str, contents: impl AsRef<[u8]>) -> PathBuf {
            let path = self.0.join(name);
            fs::write(&path, contents).expect("write fixture");
            path
        }
    }

    impl Drop for TestDirectory {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn index_ignores_fenced_headings_and_computes_section_end() {
        let directory = TestDirectory::new();
        let path = directory.write(
            "skill.md",
            "# Intro\n```text\n## hidden\n```\n## Details\nbody\n### Nested\nchild\n## End\nend\n",
        );
        let reader = SkillDocumentReader::new(path).unwrap();

        assert_eq!(
            reader
                .index()
                .iter()
                .map(|heading| heading.heading.as_str())
                .collect::<Vec<_>>(),
            vec!["# Intro", "## Details", "### Nested", "## End"]
        );
        assert_eq!(reader.index()[1].section_end, reader.index()[2].byte_start);
        assert_eq!(reader.index()[2].section_end, reader.index()[3].byte_start);
    }

    #[test]
    fn section_chunks_are_bounded_and_continue_to_section_eof() {
        let directory = TestDirectory::new();
        let path = directory.write("skill.md", "## Details\n0123456789\nabcdefghij\n## End\n");
        let reader = SkillDocumentReader::new(path).unwrap();

        let chunks = reader.read_section("## Details", 9).unwrap();

        assert!(chunks.len() > 2);
        assert!(!chunks[0].section_eof);
        assert!(chunks.last().unwrap().section_eof);
        assert!(!chunks.last().unwrap().file_eof);
        assert_eq!(
            chunks
                .iter()
                .map(|chunk| chunk.text.as_str())
                .collect::<Vec<_>>()
                .join(""),
            "## Details\n0123456789\nabcdefghij\n"
        );
        assert_eq!(
            chunks[..chunks.len() - 1]
                .iter()
                .map(|chunk| chunk.next_offset)
                .collect::<Vec<_>>(),
            chunks[1..]
                .iter()
                .map(|chunk| chunk.byte_start)
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn read_document_delivers_all_content_through_file_eof() {
        let expected = "# Skill\nintro あいうえお\n## Branch\nselected body\n";
        let directory = TestDirectory::new();
        let path = directory.write("skill.md", expected);
        let reader = SkillDocumentReader::new(&path).unwrap();

        let actual = reader.read_document(7).unwrap();

        assert_eq!(actual, expected);
        assert_eq!(actual.as_bytes(), fs::read(path).unwrap().as_slice());
    }

    #[test]
    fn utf8_boundary_never_splits_multibyte_character() {
        let directory = TestDirectory::new();
        let path = directory.write("skill.md", "## 詳細\nあいうえお\n");
        let reader = SkillDocumentReader::new(path).unwrap();
        let heading = reader.find_heading("詳細").unwrap();
        let max_bytes = (heading.byte_end - heading.byte_start + 2) as i128;

        let chunk = reader.chunk(Some(&heading.heading), 0, max_bytes).unwrap();

        assert!(chunk.byte_end - chunk.byte_start <= max_bytes as usize);
        assert_eq!(
            chunk.text.as_bytes(),
            &reader.data[chunk.byte_start..chunk.byte_end]
        );
        assert_eq!(
            std::str::from_utf8(&reader.data[chunk.byte_start..chunk.byte_end]).unwrap(),
            chunk.text
        );
    }

    #[test]
    fn file_eof_is_distinct_from_section_eof() {
        let directory = TestDirectory::new();
        let path = directory.write("skill.md", "## First\none\n## Last\n最後\n");
        let reader = SkillDocumentReader::new(path).unwrap();

        let first = reader.read_section("First", 100).unwrap().pop().unwrap();
        let last = reader.read_section("Last", 100).unwrap().pop().unwrap();

        assert!(first.section_eof);
        assert!(!first.file_eof);
        assert!(last.section_eof);
        assert!(last.file_eof);
    }

    #[test]
    fn missing_heading_is_typed_failure() {
        let directory = TestDirectory::new();
        let path = directory.write("skill.md", "# Skill\n");
        let reader = SkillDocumentReader::new(path).unwrap();

        let error = reader
            .read_section("Missing", DEFAULT_MAX_BYTES)
            .unwrap_err();

        assert_eq!(error.code, "heading_not_found");
        assert_eq!(error.detail, "Missing");
    }

    #[test]
    fn chunk_rejects_invalid_size_before_resolving_heading() {
        let reader = SkillDocumentReader::from_bytes("skill.md", b"# Skill\n".to_vec()).unwrap();

        let error = reader.chunk(Some("Missing"), 0, 0).unwrap_err();

        assert_eq!(error.code, "invalid_max_bytes");
        assert_eq!(error.detail, "0");
    }

    #[test]
    fn parent_and_nested_branches_are_read_only_when_selected() {
        let directory = TestDirectory::new();
        let parts = [
            (
                "Operation",
                "## Operation\nCommon constraints; choose A or B.\n",
            ),
            ("A", "### A\nACTIVE_A\n"),
            ("Retry A", "#### Retry A\nRECOVERY_A\n"),
            ("B", "### B\nINACTIVE_B\n"),
            ("Closeout", "## Closeout\nLATER_STAGE\n"),
        ];
        let contents = parts
            .iter()
            .map(|(_, text)| *text)
            .collect::<Vec<_>>()
            .join("");
        let path = directory.write("skill.md", contents);
        let reader = SkillDocumentReader::new(path).unwrap();

        for (heading, expected) in parts {
            let chunks = reader.read_section(heading, 100_000).unwrap();
            assert_eq!(
                chunks
                    .iter()
                    .map(|chunk| chunk.text.as_str())
                    .collect::<Vec<_>>()
                    .join(""),
                expected
            );
            assert!(chunks.last().unwrap().section_eof);
            assert_eq!(chunks.last().unwrap().file_eof, heading == "Closeout");
        }
    }

    #[test]
    fn continuation_cannot_cross_into_an_unselected_child() {
        let directory = TestDirectory::new();
        let path = directory.write("skill.md", "## Common\nrules\n### Child\nbody\n");
        let reader = SkillDocumentReader::new(path).unwrap();
        let parent = reader.read_section("Common", 7).unwrap().pop().unwrap();

        assert_eq!(
            parent.next_offset,
            reader.find_heading("Child").unwrap().byte_start
        );
        let at_eof = reader
            .chunk(
                Some("Common"),
                parent.next_offset as i128,
                DEFAULT_MAX_BYTES,
            )
            .unwrap_err();
        assert_eq!(at_eof.code, "offset_at_eof");
        let after_eof = reader
            .chunk(
                Some("Common"),
                parent.next_offset as i128 + 1,
                DEFAULT_MAX_BYTES,
            )
            .unwrap_err();
        assert_eq!(after_eof.code, "offset_out_of_section");
    }
}

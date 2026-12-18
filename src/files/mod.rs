use crate::diagnostics::Diagnostic;
use crate::lexer::Span;
use crate::types::DeclaredType;
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::{BufReader, BufWriter, Read, Seek, SeekFrom, Write};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Text,
    Binary,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileMode {
    Write,
    Read,
    Append,
}

pub struct TextHandle {
    pub path: String,
    pub mode: FileMode,
    pub reader: Option<BufReader<File>>,
    pub writer: Option<BufWriter<File>>,
}

pub struct BinaryHandle {
    pub path: String,
    pub mode: FileMode,
    pub record_type: String,
    pub reader: Option<BufReader<File>>,
    pub writer: Option<BufWriter<File>>,
}

pub enum FileHandle {
    Text(TextHandle),
    Binary(BinaryHandle),
}

#[derive(Default)]
pub struct FileManager {
    handles: HashMap<String, FileHandle>,
}

impl FileManager {
    pub fn binary_write_record(
        &mut self,
        name: &str,
        record_type: &str,
        payload: &[u8],
        span: Span,
    ) -> Result<(), Diagnostic> {
        match self.handle(name) {
            Some(FileHandle::Binary(handle)) if handle.mode != FileMode::Read => {
                let writer = handle.writer.as_mut().ok_or_else(|| {
                    Diagnostic::runtime(format!("Binary file '{}' cannot be written", name), span)
                })?;
                let type_bytes = record_type.as_bytes();
                let type_len = u32::try_from(type_bytes.len()).map_err(|_| {
                    Diagnostic::runtime("Binary record type name is too long", span)
                })?;
                writer.write_all(&type_len.to_le_bytes()).map_err(|error| {
                    Diagnostic::runtime(format!("Cannot write binary record: {}", error), span)
                })?;
                writer.write_all(type_bytes).map_err(|error| {
                    Diagnostic::runtime(format!("Cannot write binary record: {}", error), span)
                })?;
                writer
                    .write_all(&(payload.len() as u64).to_le_bytes())
                    .map_err(|error| {
                        Diagnostic::runtime(format!("Cannot write binary record: {}", error), span)
                    })?;
                writer.write_all(payload).map_err(|error| {
                    Diagnostic::runtime(format!("Cannot write binary record: {}", error), span)
                })
            }
            Some(FileHandle::Binary(_)) => Err(Diagnostic::runtime(
                format!("Binary file '{}' is opened read-only", name),
                span,
            )),
            Some(FileHandle::Text(_)) => Err(Diagnostic::runtime(
                format!("File '{}' is text, not binary", name),
                span,
            )),
            None => Err(Diagnostic::runtime(
                format!("File '{}' is not open", name),
                span,
            )),
        }
    }
    pub fn open(
        &mut self,
        name: &str,
        path: &Path,
        declared: &DeclaredType,
        mode: FileMode,
        span: Span,
    ) -> Result<(), Diagnostic> {
        if self.handles.contains_key(name) {
            return Err(Diagnostic::runtime(
                format!("File '{}' is already open", name),
                span,
            ));
        }
        match declared {
            DeclaredType::TextFile => {
                let mut options = OpenOptions::new();
                options
                    .read(mode == FileMode::Read)
                    .write(mode != FileMode::Read)
                    .append(mode == FileMode::Append)
                    .create(mode != FileMode::Read)
                    .truncate(mode == FileMode::Write);
                let file = options.open(path).map_err(|error| {
                    Diagnostic::runtime(
                        format!("Cannot open text file '{}': {}", path.display(), error),
                        span,
                    )
                })?;
                let (reader, writer) = match mode {
                    FileMode::Read => (Some(BufReader::new(file)), None),
                    FileMode::Write | FileMode::Append => (None, Some(BufWriter::new(file))),
                };
                self.handles.insert(
                    name.to_string(),
                    FileHandle::Text(TextHandle {
                        path: path.display().to_string(),
                        mode,
                        reader,
                        writer,
                    }),
                );
            }
            DeclaredType::BinaryFile(record_type) => {
                let mut options = OpenOptions::new();
                options
                    .read(mode == FileMode::Read)
                    .write(mode != FileMode::Read)
                    .append(mode == FileMode::Append)
                    .create(mode != FileMode::Read)
                    .truncate(mode == FileMode::Write);
                let file = options.open(path).map_err(|error| {
                    Diagnostic::runtime(
                        format!("Cannot open binary file '{}': {}", path.display(), error),
                        span,
                    )
                })?;
                let (reader, writer) = match mode {
                    FileMode::Read => (Some(BufReader::new(file)), None),
                    FileMode::Write | FileMode::Append => (None, Some(BufWriter::new(file))),
                };
                self.handles.insert(
                    name.to_string(),
                    FileHandle::Binary(BinaryHandle {
                        path: path.display().to_string(),
                        mode,
                        record_type: record_type.clone(),
                        reader,
                        writer,
                    }),
                );
            }
            _ => {
                return Err(Diagnostic::runtime(
                    format!("Variable '{}' is not a file variable", name),
                    span,
                ));
            }
        }
        Ok(())
    }

    pub fn close(&mut self, name: &str, span: Span) -> Result<(), Diagnostic> {
        let key = name.to_string();
        match self.handles.get_mut(&key) {
            Some(FileHandle::Text(handle)) => {
                if let Some(writer) = &mut handle.writer {
                    writer.flush().map_err(|error| {
                        Diagnostic::runtime(
                            format!("Cannot flush text file '{}': {}", handle.path, error),
                            span,
                        )
                    })?;
                }
            }
            Some(FileHandle::Binary(handle)) => {
                if let Some(writer) = &mut handle.writer {
                    writer.flush().map_err(|error| {
                        Diagnostic::runtime(
                            format!("Cannot flush binary file '{}': {}", handle.path, error),
                            span,
                        )
                    })?;
                }
            }
            None => {
                return Err(Diagnostic::runtime(
                    format!("File '{}' is not open", name),
                    span,
                ));
            }
        }
        self.handles.remove(&key);
        Ok(())
    }

    pub fn handle(&mut self, name: &str) -> Option<&mut FileHandle> {
        self.handles.get_mut(name)
    }

    pub fn is_open(&self, name: &str) -> bool {
        self.handles.contains_key(name)
    }

    pub fn text_read_all(&mut self, name: &str, span: Span) -> Result<String, Diagnostic> {
        match self.handle(name) {
            Some(FileHandle::Text(handle)) if handle.mode == FileMode::Read => {
                let reader = handle.reader.as_mut().ok_or_else(|| {
                    Diagnostic::runtime(format!("Text file '{}' cannot be read", name), span)
                })?;
                let mut content = String::new();
                reader.read_to_string(&mut content).map_err(|error| {
                    Diagnostic::runtime(
                        format!("Cannot read text file '{}': {}", handle.path, error),
                        span,
                    )
                })?;
                Ok(content)
            }
            Some(FileHandle::Text(_)) => Err(Diagnostic::runtime(
                format!("Text file '{}' is not opened for reading", name),
                span,
            )),
            Some(FileHandle::Binary(_)) => Err(Diagnostic::runtime(
                format!("File '{}' is binary, not text", name),
                span,
            )),
            None => Err(Diagnostic::runtime(
                format!("File '{}' is not open", name),
                span,
            )),
        }
    }

    pub fn text_read_line(&mut self, name: &str, span: Span) -> Result<String, Diagnostic> {
        use std::io::BufRead;
        match self.handle(name) {
            Some(FileHandle::Text(handle)) if handle.mode == FileMode::Read => {
                let reader = handle.reader.as_mut().ok_or_else(|| {
                    Diagnostic::runtime(format!("Text file '{}' cannot be read", name), span)
                })?;
                let mut line = String::new();
                let bytes = reader.read_line(&mut line).map_err(|error| {
                    Diagnostic::runtime(
                        format!("Cannot read text file '{}': {}", handle.path, error),
                        span,
                    )
                })?;
                if bytes == 0 {
                    return Err(Diagnostic::runtime(
                        format!("End of text file '{}' reached", name),
                        span,
                    ));
                }
                if line.ends_with('\n') {
                    line.pop();
                    if line.ends_with('\r') {
                        line.pop();
                    }
                } else if line.ends_with('\r') {
                    line.pop();
                }
                Ok(line)
            }
            Some(FileHandle::Text(_)) => Err(Diagnostic::runtime(
                format!("Text file '{}' is not opened for reading", name),
                span,
            )),
            Some(FileHandle::Binary(_)) => Err(Diagnostic::runtime(
                format!("File '{}' is binary, not text", name),
                span,
            )),
            None => Err(Diagnostic::runtime(
                format!("File '{}' is not open", name),
                span,
            )),
        }
    }

    pub fn binary_read_record(
        &mut self,
        name: &str,
        span: Span,
    ) -> Result<(String, Vec<u8>), Diagnostic> {
        match self.handle(name) {
            Some(FileHandle::Binary(handle)) if handle.mode == FileMode::Read => {
                let reader = handle.reader.as_mut().ok_or_else(|| {
                    Diagnostic::runtime(format!("Binary file '{}' cannot be read", name), span)
                })?;
                let mut len = [0u8; 4];
                let mut first = [0u8; 1];
                match reader.read(&mut first) {
                    Ok(0) => {
                        return Err(Diagnostic::runtime(
                            format!("End of binary file '{}' reached", name),
                            span,
                        ));
                    }
                    Ok(_) => {
                        reader.seek(SeekFrom::Current(-1)).map_err(|error| {
                            Diagnostic::runtime(
                                format!("Cannot read binary file '{}': {}", handle.path, error),
                                span,
                            )
                        })?;
                    }
                    Err(error) => {
                        return Err(Diagnostic::runtime(
                            format!("Cannot read binary file '{}': {}", handle.path, error),
                            span,
                        ));
                    }
                }
                if reader.read_exact(&mut len).is_err() {
                    return Err(Diagnostic::runtime(
                        "Truncated binary record type length",
                        span,
                    ));
                }
                let type_len = u32::from_le_bytes(len) as usize;
                if type_len == 0 || type_len > 1_048_576 {
                    return Err(Diagnostic::runtime(
                        "Malformed binary record type name",
                        span,
                    ));
                }
                let mut type_bytes = vec![0u8; type_len];
                reader
                    .read_exact(&mut type_bytes)
                    .map_err(|_| Diagnostic::runtime("Truncated binary record type name", span))?;
                let record_type = String::from_utf8(type_bytes).map_err(|_| {
                    Diagnostic::runtime("Malformed UTF-8 binary record type name", span)
                })?;
                let mut payload_len = [0u8; 8];
                reader.read_exact(&mut payload_len).map_err(|_| {
                    Diagnostic::runtime("Truncated binary record payload length", span)
                })?;
                let payload_len = u64::from_le_bytes(payload_len);
                let payload_len = usize::try_from(payload_len).map_err(|_| {
                    Diagnostic::runtime("Binary record payload size is too large", span)
                })?;
                let mut payload = vec![0u8; payload_len];
                reader
                    .read_exact(&mut payload)
                    .map_err(|_| Diagnostic::runtime("Truncated binary record payload", span))?;
                Ok((record_type, payload))
            }
            Some(FileHandle::Binary(_)) => Err(Diagnostic::runtime(
                format!("Binary file '{}' is opened write-only", name),
                span,
            )),
            Some(FileHandle::Text(_)) => Err(Diagnostic::runtime(
                format!("File '{}' is text, not binary", name),
                span,
            )),
            None => Err(Diagnostic::runtime(
                format!("File '{}' is not open", name),
                span,
            )),
        }
    }

    pub fn text_write(&mut self, name: &str, content: &str, span: Span) -> Result<(), Diagnostic> {
        match self.handle(name) {
            Some(FileHandle::Text(handle)) if handle.mode != FileMode::Read => {
                let writer = handle.writer.as_mut().ok_or_else(|| {
                    Diagnostic::runtime(format!("Text file '{}' cannot be written", name), span)
                })?;
                writer.write_all(content.as_bytes()).map_err(|error| {
                    Diagnostic::runtime(
                        format!("Cannot write text file '{}': {}", handle.path, error),
                        span,
                    )
                })
            }
            Some(FileHandle::Text(_)) => Err(Diagnostic::runtime(
                format!("Text file '{}' is opened read-only", name),
                span,
            )),
            Some(FileHandle::Binary(_)) => Err(Diagnostic::runtime(
                format!("File '{}' is binary, not text", name),
                span,
            )),
            None => Err(Diagnostic::runtime(
                format!("File '{}' is not open", name),
                span,
            )),
        }
    }

    pub fn eof_text(&mut self, name: &str, span: Span) -> Result<bool, Diagnostic> {
        match self.handle(name) {
            Some(FileHandle::Text(handle)) if handle.mode == FileMode::Read => {
                let reader = handle.reader.as_mut().ok_or_else(|| {
                    Diagnostic::runtime(format!("Text file '{}' cannot be read", name), span)
                })?;
                let position = reader.stream_position().map_err(|error| {
                    Diagnostic::runtime(
                        format!("Cannot inspect text file '{}': {}", handle.path, error),
                        span,
                    )
                })?;
                let end = reader.get_ref().seek(SeekFrom::End(0)).map_err(|error| {
                    Diagnostic::runtime(
                        format!("Cannot inspect text file '{}': {}", handle.path, error),
                        span,
                    )
                })?;
                reader.seek(SeekFrom::Start(position)).map_err(|error| {
                    Diagnostic::runtime(
                        format!("Cannot inspect text file '{}': {}", handle.path, error),
                        span,
                    )
                })?;
                Ok(position >= end)
            }
            Some(FileHandle::Text(_)) => Err(Diagnostic::runtime(
                format!(
                    "EOF is invalid for text file '{}' in write or append mode",
                    name
                ),
                span,
            )),
            Some(FileHandle::Binary(_)) => Ok(false),
            None => Err(Diagnostic::runtime(
                format!("File '{}' is not open", name),
                span,
            )),
        }
    }
}

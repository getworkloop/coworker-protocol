//! Length-prefixed UTF-8 messages between the evaluator and its native adapter.
use std::convert::TryFrom;
use std::io::{self, Read, Write};

pub const TOOL_TURN: &str = "\x01rbel-tool-turn";

const MAX_FRAME: usize = 1024 * 1024;

pub fn read(input: &mut impl Read) -> io::Result<Option<String>> {
    let mut length = [0; 4];
    if input.read(&mut length[..1])? == 0 {
        return Ok(None);
    }
    input.read_exact(&mut length[1..])?;
    let length = u32::from_le_bytes(length) as usize;
    if length > MAX_FRAME {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "adapter frame too large",
        ));
    }
    let mut bytes = vec![0; length];
    input.read_exact(&mut bytes)?;
    String::from_utf8(bytes)
        .map(Some)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

pub fn write(output: &mut impl Write, text: &str) -> io::Result<()> {
    if text.len() > MAX_FRAME {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "adapter frame too large",
        ));
    }
    output.write_all(&(text.len() as u32).to_le_bytes())?;
    output.write_all(text.as_bytes())?;
    output.flush()
}

pub fn required(input: &mut impl Read) -> io::Result<String> {
    read(input)?.ok_or_else(|| io::ErrorKind::UnexpectedEof.into())
}

pub fn read_fields(input: &mut impl Read) -> io::Result<Vec<String>> {
    let count = required(input)?.parse::<u16>()
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    (0..count).map(|_| required(input)).collect()
}

pub fn write_fields(output: &mut impl Write, fields: &[String]) -> io::Result<()> {
    let count = u16::try_from(fields.len())
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, error))?;
    write(output, &count.to_string())?;
    for field in fields {
        write(output, field)?;
    }
    Ok(())
}

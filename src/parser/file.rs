use nom::IResult;
use nom::Parser;
use nom::error::ErrorKind;
use nom::multi::count;

use crate::parser::frame::{Frame, parse_aseprite_frame};
use crate::parser::header::{AsepriteHeader, parse_aseprite_header};

#[derive(Debug, PartialEq)]
pub struct AsepriteFile<'a> {
    pub header: AsepriteHeader,
    pub frames: Vec<Frame<'a>>,
}

pub fn parse_aseprite_file(input: &[u8]) -> IResult<&[u8], AsepriteFile<'_>> {
    let (input, header) = parse_aseprite_header(input)?;
    let (input, frames) = count(parse_aseprite_frame, header.frames as usize).parse(input)?;
    if !input.is_empty() {
        return Err(nom::Err::Error(nom::error::Error::new(
            input,
            ErrorKind::Eof,
        )));
    }
    Ok((input, AsepriteFile { header, frames }))
}

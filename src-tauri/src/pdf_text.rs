use lopdf::{content::Operation, dictionary, Dictionary, Document, Object, Stream, StringFormat};
use std::{collections::HashMap, fmt::Write, fs, path::PathBuf};
use ttf_parser::{Face, GlyphId};

const FONT_SIZE: i64 = 9;

struct Font {
    bytes: Vec<u8>,
    name: &'static str,
    glyphs: Vec<(char, GlyphId, i64)>,
}

#[derive(Clone, Copy)]
pub(crate) struct Character {
    font: usize,
    code: u16,
    advance: i64,
}

pub(crate) struct PdfText {
    fonts: Vec<Font>,
    characters: HashMap<char, Character>,
}

impl PdfText {
    pub(crate) fn new() -> Result<Self, String> {
        let folder = std::env::var_os("SystemRoot")
            .map(PathBuf::from)
            .ok_or("Unable to locate the Windows fonts for PDF export.")?
            .join("Fonts");
        let fonts = [
            ("Consolas", "consola.ttf"),
            ("SegoeUI", "segoeui.ttf"),
            ("SegoeUISymbol", "seguisym.ttf"),
            ("SegoeUIEmoji", "seguiemj.ttf"),
            ("Arial", "arial.ttf"),
        ]
        .into_iter()
        .filter_map(|(name, file)| {
            let bytes = fs::read(folder.join(file)).ok()?;
            let face = Face::parse(&bytes, 0).ok()?;
            if !face.is_outline_embedding_allowed()
                || face.permissions() == Some(ttf_parser::Permissions::Restricted)
            {
                return None;
            }
            Some(Font {
                bytes,
                name,
                glyphs: Vec::new(),
            })
        })
        .collect::<Vec<_>>();
        if fonts.is_empty() {
            return Err("No embeddable Windows fonts were found for PDF export.".into());
        }
        Ok(Self {
            fonts,
            characters: HashMap::new(),
        })
    }

    fn character(&mut self, value: char) -> Result<Character, String> {
        if let Some(character) = self.characters.get(&value) {
            return Ok(*character);
        }
        for (index, font) in self.fonts.iter_mut().enumerate() {
            let face = Face::parse(&font.bytes, 0).map_err(|e| e.to_string())?;
            let Some(glyph) = face.glyph_index(value) else {
                continue;
            };
            let advance = i64::from(face.glyph_hor_advance(glyph).unwrap_or(0)) * 1000
                / i64::from(face.units_per_em());
            let code = u16::try_from(font.glyphs.len() + 1)
                .map_err(|_| "The PDF uses too many distinct characters.")?;
            font.glyphs.push((value, glyph, advance));
            let character = Character {
                font: index,
                code,
                advance,
            };
            self.characters.insert(value, character);
            return Ok(character);
        }
        Err(format!(
            "No PDF font contains the character {value:?} (U+{:04X}).",
            value as u32
        ))
    }

    pub(crate) fn wrap(&mut self, line: &str, points: i64) -> Result<Vec<Vec<Character>>, String> {
        let mut lines = vec![Vec::new()];
        let max_width = points * 1000 / FONT_SIZE;
        let mut width = 0;
        for character in line.chars().flat_map(|c| {
            if c == '\t' {
                [' '; 4].into_iter().take(4)
            } else {
                [c; 4].into_iter().take(1)
            }
        }) {
            let character = self.character(character)?;
            if width + character.advance > max_width && width > 0 {
                lines.push(Vec::new());
                width = 0;
            }
            lines.last_mut().unwrap().push(character);
            width += character.advance;
        }
        Ok(lines)
    }

    pub(crate) fn draw(operations: &mut Vec<Operation>, line: &[Character], x: i64, y: i64) {
        if line.is_empty() {
            return;
        }
        operations.push(Operation::new("BT", vec![]));
        operations.push(Operation::new("Td", vec![x.into(), y.into()]));
        for run in line.chunk_by(|first, second| first.font == second.font) {
            let resource = format!("F{}", run[0].font);
            operations.push(Operation::new(
                "Tf",
                vec![Object::Name(resource.into_bytes()), FONT_SIZE.into()],
            ));
            let codes = run
                .iter()
                .flat_map(|character| character.code.to_be_bytes())
                .collect();
            operations.push(Operation::new(
                "Tj",
                vec![Object::String(codes, StringFormat::Hexadecimal)],
            ));
        }
        operations.push(Operation::new("ET", vec![]));
    }

    pub(crate) fn embed(self, doc: &mut Document) -> Result<Dictionary, String> {
        let mut resources = Dictionary::new();
        for (index, font) in self
            .fonts
            .into_iter()
            .enumerate()
            .filter(|(_, font)| !font.glyphs.is_empty())
        {
            let face = Face::parse(&font.bytes, 0).map_err(|e| e.to_string())?;
            let scale = |units: i16| i64::from(units) * 1000 / i64::from(face.units_per_em());
            let bbox = face.global_bounding_box();
            let file = doc.add_object(Stream::new(
                dictionary! {"Length1" => font.bytes.len() as i64},
                font.bytes.clone(),
            ));
            let descriptor = doc.add_object(dictionary! {
                "Type" => "FontDescriptor", "FontName" => font.name, "Flags" => 32,
                "FontBBox" => vec![scale(bbox.x_min).into(), scale(bbox.y_min).into(), scale(bbox.x_max).into(), scale(bbox.y_max).into()],
                "ItalicAngle" => face.italic_angle(), "Ascent" => scale(face.ascender()),
                "Descent" => scale(face.descender()), "CapHeight" => scale(face.capital_height().unwrap_or(face.ascender())),
                "StemV" => 80, "FontFile2" => file
            });
            let glyph_map = [0, 0]
                .into_iter()
                .chain(
                    font.glyphs
                        .iter()
                        .flat_map(|(_, glyph, _)| glyph.0.to_be_bytes()),
                )
                .collect();
            let glyph_map = doc.add_object(Stream::new(dictionary! {}, glyph_map));
            let widths = font
                .glyphs
                .iter()
                .map(|(_, _, width)| (*width).into())
                .collect::<Vec<Object>>();
            let descendant = doc.add_object(dictionary! {
                "Type" => "Font", "Subtype" => "CIDFontType2", "BaseFont" => font.name,
                "CIDSystemInfo" => dictionary! {"Registry" => Object::string_literal("Adobe"), "Ordering" => Object::string_literal("Identity"), "Supplement" => 0},
                "FontDescriptor" => descriptor, "CIDToGIDMap" => glyph_map,
                "W" => vec![Object::Integer(1), Object::Array(widths)]
            });
            let mut cmap = String::from("/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n/CMapName /NdcUnicode def\n/CMapType 2 def\n1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n");
            let mut code = 1;
            for group in font.glyphs.chunks(100) {
                writeln!(cmap, "{} beginbfchar", group.len()).unwrap();
                for (character, _, _) in group {
                    write!(cmap, "<{code:04X}> <").unwrap();
                    for unit in character.encode_utf16(&mut [0; 2]) {
                        write!(cmap, "{unit:04X}").unwrap();
                    }
                    cmap.push_str(">\n");
                    code += 1;
                }
                cmap.push_str("endbfchar\n");
            }
            cmap.push_str("endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend\n");
            let unicode = doc.add_object(Stream::new(dictionary! {}, cmap.into_bytes()));
            let font_id = doc.add_object(dictionary! {
                "Type" => "Font", "Subtype" => "Type0", "BaseFont" => font.name, "Encoding" => "Identity-H",
                "DescendantFonts" => vec![Object::Reference(descendant)], "ToUnicode" => unicode
            });
            resources.set(format!("F{index}"), font_id);
        }
        Ok(resources)
    }
}

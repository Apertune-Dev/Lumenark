//! Metadata of photos as XMP, which other applications understand (ADR-027). No access to files.

mod document;

use lumenark_catalog::PhotoMetadata;
use lumenark_core::{ColorLabel, EditGraph, Flag, ImageId, MAX_RATING};
use roxmltree::Document;
use thiserror::Error;

use self::document::{NewProperties, Properties, Property};

const XMP: &str = "http://ns.adobe.com/xap/1.0/";
/// Contains the flags of recent versions of Lightroom.
const MEDIA: &str = "http://ns.adobe.com/xmp/1.0/DynamicMedia/";
const DC: &str = "http://purl.org/dc/elements/1.1/";
const LIGHTROOM: &str = "http://ns.adobe.com/lightroom/1.0/";
const CAMERA_RAW: &str = "http://ns.adobe.com/camera-raw-settings/1.0/";
const DARKTABLE: &str = "http://darktable.sf.net/";
/// Never change this, or existing files lose their meaning.
const LUMENARK: &str = "https://github.com/Apertune-Dev/Lumenark/ns/1.0/";

/// Everything that [`update`] writes.
const OWN: [Property; 5] = [
    (XMP, "Rating"),
    (XMP, "Label"),
    (DC, "subject"),
    (LIGHTROOM, "hierarchicalSubject"),
    (LUMENARK, ""),
];

/// Names edits of a version whose edits cannot be read.
const OTHER_VERSION: &str = "Another version of Lumenark";

/// Between the names of nested keywords.
const SEPARATOR: char = '|';

const EMPTY: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/" x:xmptk="Lumenark">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
 </rdf:RDF>
</x:xmpmeta>
"#;

#[derive(Error, Debug)]
pub enum XmpError {
    #[error("The XMP file is damaged: {0}")]
    Damaged(#[from] roxmltree::Error),

    #[error("The file does not contain XMP metadata")]
    NoXmp,

    #[error("The XMP file has an unusual structure, so it was not changed")]
    Unsupported,

    #[error("Edits cannot be stored: {0}")]
    Edits(#[from] lumenark_core::CoreError),
}

/// The content of a sidecar.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sidecar {
    pub metadata: PhotoMetadata,
    /// Applications with edits in the file that cannot be used here.
    pub foreign_edits: Vec<&'static str>,
}

impl Sidecar {
    pub fn has_unreadable_edits(&self) -> bool {
        self.foreign_edits.contains(&OTHER_VERSION)
    }
}

/// Read a sidecar of any application. The edits still need the ID of the photo.
pub fn read(text: &str) -> Result<Sidecar, XmpError> {
    let document = Document::parse(text)?;
    let properties = Properties::new(&document).ok_or(XmpError::NoXmp)?;

    let stars = |number: f32| number.round().clamp(0.0, f32::from(MAX_RATING)) as u8;
    let rating = properties.number((XMP, "Rating")).unwrap_or(0.0);
    // Rejected photos have no stars in most applications.
    let own_rating = properties.number((LUMENARK, "Rating"));
    let is_own = properties.value((LUMENARK, "Version")).is_some();
    let pick: Property = if is_own {
        (LUMENARK, "Pick")
    } else {
        (MEDIA, "pick")
    };
    let pick = properties.number(pick).unwrap_or(0.0);
    let flag = if rating < 0.0 || pick < 0.0 {
        Flag::Reject
    } else if pick > 0.0 {
        Flag::Pick
    } else {
        Flag::None
    };

    let mut foreign_edits = Vec::new();
    let edits = properties.value((LUMENARK, "EditGraph"));
    let edits = match edits.map(EditGraph::from_json) {
        Some(Ok(graph)) => Some(graph),
        Some(Err(_)) => {
            foreign_edits.push(OTHER_VERSION);
            None
        }
        None => None,
    };
    // Otherwise, they are known already.
    if !is_own {
        let settings = properties.value((CAMERA_RAW, "HasSettings"));
        let is_unedited = settings.is_some_and(|value| value.eq_ignore_ascii_case("false"));
        if properties.has_namespace(CAMERA_RAW) && !is_unedited {
            foreign_edits.push("Lightroom or Camera Raw");
        }
        if properties.element((DARKTABLE, "history")).is_some() {
            foreign_edits.push("darktable");
        }
    }

    Ok(Sidecar {
        metadata: PhotoMetadata {
            rating: stars(own_rating.filter(|_| rating < 0.0).unwrap_or(rating)),
            label: read_label(&properties),
            flag,
            keywords: read_keywords(&properties, is_own),
            edits,
        },
        foreign_edits,
    })
}

fn read_label(properties: &Properties) -> Option<ColorLabel> {
    if let Some(name) = properties.value((XMP, "Label")) {
        return ColorLabel::from_name(&name.to_lowercase());
    }
    let numbers = properties.list((DARKTABLE, "colorlabels"));
    Some(match *numbers.first()? {
        "0" => ColorLabel::Red,
        "1" => ColorLabel::Yellow,
        "2" => ColorLabel::Green,
        "3" => ColorLabel::Blue,
        "4" => ColorLabel::Purple,
        _ => return None,
    })
}

fn read_keywords(properties: &Properties, is_own: bool) -> Vec<Vec<String>> {
    let nested = properties.list((LIGHTROOM, "hierarchicalSubject"));
    let nested = nested.iter().map(|path| {
        let names = path.split(SEPARATOR).map(str::trim);
        let names = names.filter(|name| !name.is_empty());
        names.map(String::from).collect::<Vec<_>>()
    });
    // darktable describes its own work with some.
    let is_useful = |path: &Vec<String>| match path.as_slice() {
        [] => false,
        [first, _, ..] => is_own || first != "darktable",
        _ => true,
    };
    let mut keywords: Vec<_> = nested.filter(is_useful).collect();
    let is_same = |a: &str, b: &str| a.to_lowercase() == b.to_lowercase();
    // The flat list repeats the nested ones.
    for name in properties.list((DC, "subject")) {
        if !keywords.iter().flatten().any(|known| is_same(known, name)) {
            keywords.push(vec![name.to_string()]);
        }
    }
    // Other applications also list the keywords around one. Files of Lumenark contain exactly
    // those of the photo.
    if !is_own {
        let all = keywords.clone();
        let is_around = |path: &Vec<String>, other: &Vec<String>| {
            other.len() > path.len() && other.starts_with(path)
        };
        keywords.retain(|path| !all.iter().any(|other| is_around(path, other)));
    }
    keywords.sort();
    keywords.dedup();
    keywords
}

/// The text of a sidecar with new information. All properties of other applications in the
/// `existing` one stay as they are.
///
/// Fails if that is not possible.
pub fn update(
    existing: Option<&str>,
    metadata: &PhotoMetadata,
    variant: ImageId,
) -> Result<String, XmpError> {
    let text = existing.unwrap_or(EMPTY);
    let document = Document::parse(text)?;
    let properties = Properties::new(&document).ok_or(XmpError::NoXmp)?;
    if !properties.is_open(text) {
        return Err(XmpError::Unsupported);
    }
    let result = properties.replace(text, &OWN, &new_properties(metadata, variant)?);
    // Nobody should lose anything because of a file that is not expected here.
    let written = read(&result).map_err(|_| XmpError::Unsupported)?;
    if comparable(&written.metadata) != comparable(metadata) {
        return Err(XmpError::Unsupported);
    }
    Ok(result)
}

/// Without what a file cannot contain exactly, or in another order.
fn comparable(metadata: &PhotoMetadata) -> (u8, Option<ColorLabel>, Flag, usize, bool) {
    let has_edits = metadata.edits.is_some();
    let count = metadata.keywords.len();
    (
        metadata.rating,
        metadata.label,
        metadata.flag,
        count,
        has_edits,
    )
}

fn new_properties(metadata: &PhotoMetadata, variant: ImageId) -> Result<NewProperties, XmpError> {
    let mut new = NewProperties {
        namespaces: vec![("xmp", XMP), ("lumenark", LUMENARK)],
        values: vec![
            ("lumenark:Version", "1".into()),
            ("lumenark:VariantId", variant.to_string()),
        ],
        ..NewProperties::default()
    };
    if metadata.flag == Flag::Reject {
        new.values.push(("xmp:Rating", "-1".into()));
        new.values
            .push(("lumenark:Rating", metadata.rating.to_string()));
    } else {
        new.values.push(("xmp:Rating", metadata.rating.to_string()));
    }
    if let Some(label) = metadata.label {
        // Lightroom writes a capital letter.
        let name = label.as_str();
        let name = name[..1].to_uppercase() + &name[1..];
        new.values.push(("xmp:Label", name));
    }
    if metadata.flag == Flag::Pick {
        new.values.push(("lumenark:Pick", "1".into()));
    }
    if !metadata.keywords.is_empty() {
        new.namespaces.push(("dc", DC));
        new.namespaces.push(("lr", LIGHTROOM));
        // The separator cannot be part of a name.
        let clean = |name: &String| name.replace(SEPARATOR, "/");
        let names = metadata.keywords.iter().filter_map(|names| names.last());
        let mut names: Vec<_> = names.map(clean).collect();
        names.sort();
        names.dedup();
        new.lists.push(("dc:subject", names));
        let mut paths: Vec<_> = metadata.keywords.iter().collect();
        paths.sort();
        let path = |names: &Vec<String>| {
            let names: Vec<_> = names.iter().map(clean).collect();
            names.join(&SEPARATOR.to_string())
        };
        let paths = paths.into_iter().map(path).collect();
        new.lists.push(("lr:hierarchicalSubject", paths));
    }
    if let Some(edits) = &metadata.edits {
        new.texts.push(("lumenark:EditGraph", edits.to_json()?));
    }
    Ok(new)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(existing: Option<&str>, metadata: &PhotoMetadata) -> Result<String, XmpError> {
        update(existing, metadata, ImageId(Default::default()))
    }

    fn info() -> PhotoMetadata {
        let mut graph = EditGraph::new(ImageId(Default::default()));
        graph.base.light.exposure = 1.25;
        let sky = lumenark_core::Adjustments::with_exposure(-1.0);
        let mut layer = lumenark_core::Layer::adjustments("Sky \"<&>\" 🌅", sky);
        layer.id = lumenark_core::LayerId::nil();
        graph.layers.push(layer);
        let keyword = |path: &str| path.split('/').map(String::from).collect();
        PhotoMetadata {
            rating: 4,
            label: Some(ColorLabel::Green),
            flag: Flag::Pick,
            keywords: vec![keyword("Black & white"), keyword("Places/Italy/Rome")],
            edits: Some(graph),
        }
    }

    #[test]
    fn test_everything_is_read_again() {
        let text = write(None, &info()).unwrap();
        let sidecar = read(&text).unwrap();
        assert_eq!(sidecar.metadata, info());
        assert!(sidecar.foreign_edits.is_empty());
        // The same again changes nothing, and nothing is left when all is removed.
        assert_eq!(write(Some(&text), &info()).unwrap(), text);
        let empty = write(Some(&text), &PhotoMetadata::default()).unwrap();
        assert!(read(&empty).unwrap().metadata.is_empty());
        assert_eq!(empty, write(None, &PhotoMetadata::default()).unwrap());
    }

    #[test]
    fn test_rejected_photos_keep_their_stars() {
        let info = PhotoMetadata {
            rating: 3,
            flag: Flag::Reject,
            ..PhotoMetadata::default()
        };
        let text = write(None, &info).unwrap();
        assert!(text.contains(r#"xmp:Rating="-1""#));
        assert_eq!(read(&text).unwrap().metadata, info);
        let picked = PhotoMetadata {
            flag: Flag::None,
            ..info
        };
        let text = write(Some(&text), &picked).unwrap();
        assert_eq!(read(&text).unwrap().metadata, picked);
    }

    #[test]
    fn test_a_keyword_and_the_one_around_it() {
        let keyword = |path: &str| path.split('/').map(String::from).collect();
        let info = PhotoMetadata {
            keywords: vec![keyword("Places"), keyword("Places/Rome"), keyword("Rome")],
            ..PhotoMetadata::default()
        };
        let text = write(None, &info).unwrap();
        assert_eq!(read(&text).unwrap().metadata, info);
    }

    #[test]
    fn test_unusual_names_of_keywords() {
        let keywords = vec![
            vec!["a|b".to_string()],
            vec!["darktable".into()],
            vec!["darktable".into(), "x".into()],
        ];
        let info = PhotoMetadata {
            keywords,
            ..PhotoMetadata::default()
        };
        let text = write(None, &info).unwrap();
        let names = read(&text).unwrap().metadata.keywords;
        let names: Vec<_> = names.iter().map(|names| names.join(">")).collect();
        assert_eq!(names, ["a/b", "darktable", "darktable>x"]);
    }

    const LIGHTROOM_FILE: &str = r#"<x:xmpmeta xmlns:x="adobe:ns:meta/" x:xmptk="Adobe XMP Core 7.0">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about=""
    xmlns:xmp="http://ns.adobe.com/xap/1.0/"
    xmlns:dc="http://purl.org/dc/elements/1.1/"
    xmlns:lr="http://ns.adobe.com/lightroom/1.0/"
    xmlns:crs="http://ns.adobe.com/camera-raw-settings/1.0/"
   xmp:Rating="3"
   xmp:Label="Red"
   xmp:CreatorTool="Lightroom"
   crs:WhiteBalance="Custom"
   crs:Exposure2012="+0.50"
   crs:Highlights2012="-40"
   crs:Texture="0"
   crs:Dehaze="+12"
   crs:HueAdjustmentAqua="+5"
   crs:ToneCurveName2012="Linear"
   crs:HasCrop="True" crs:CropLeft="0.1" crs:CropTop="0" crs:CropRight="0.9" crs:CropBottom="1"
   crs:CropAngle="0">
   <dc:creator><rdf:Seq><rdf:li>A Photographer</rdf:li></rdf:Seq></dc:creator>
   <dc:subject>
    <rdf:Bag>
     <rdf:li>Italy</rdf:li>
     <rdf:li>Rome</rdf:li>
     <rdf:li>holiday</rdf:li>
    </rdf:Bag>
   </dc:subject>
   <lr:hierarchicalSubject>
    <rdf:Bag>
     <rdf:li>Places|Italy</rdf:li>
     <rdf:li>Places|Italy|Rome</rdf:li>
    </rdf:Bag>
   </lr:hierarchicalSubject>
   <crs:MaskGroupBasedCorrections><rdf:Seq><rdf:li crs:What="Correction"/></rdf:Seq></crs:MaskGroupBasedCorrections>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>
"#;

    #[test]
    fn test_read_a_file_of_lightroom() {
        let Sidecar {
            metadata,
            foreign_edits,
        } = read(LIGHTROOM_FILE).unwrap();
        assert_eq!(
            (metadata.rating, metadata.label),
            (3, Some(ColorLabel::Red))
        );
        let keywords: Vec<_> = metadata.keywords.iter().map(|k| k.join("/")).collect();
        assert_eq!(keywords, ["Places/Italy/Rome", "holiday"]);
        assert_eq!(metadata.edits, None);
        assert_eq!(foreign_edits, ["Lightroom or Camera Raw"]);
        let unedited =
            LIGHTROOM_FILE.replace("crs:HasCrop=", "crs:HasSettings=\"False\" crs:HasCrop=");
        assert!(read(&unedited).unwrap().foreign_edits.is_empty());
    }

    #[test]
    fn test_other_applications_lose_nothing() {
        let text = write(Some(LIGHTROOM_FILE), &info()).unwrap();
        for part in [
            "xmp:CreatorTool=\"Lightroom\"",
            "crs:Exposure2012=\"+0.50\"",
            "crs:Dehaze=\"+12\"",
            "<rdf:li>A Photographer</rdf:li>",
            "<rdf:li crs:What=\"Correction\"/>",
            "xmptk=\"Adobe XMP Core 7.0\"",
        ] {
            assert!(text.contains(part), "{part}");
        }
        assert!(!text.contains("holiday") && !text.contains("Label=\"Red\""));
        assert_eq!(read(&text).unwrap().metadata, info());
        // Repeated changes do not make it longer.
        let again = write(Some(&text), &PhotoMetadata::default()).unwrap();
        assert_eq!(write(Some(&again), &info()).unwrap(), text);
        // Edits that were removed here do not come back from Lightroom.
        assert_eq!(read(&again).unwrap().metadata.edits, None);
    }

    #[test]
    fn test_read_a_file_of_darktable() {
        let text = r#"<?xml version="1.0" encoding="UTF-8"?>
<x:xmpmeta xmlns:x="adobe:ns:meta/" x:xmptk="XMP Core 4.4.0-Exiv2">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about="" xmlns:xmp="http://ns.adobe.com/xap/1.0/"
    xmlns:darktable="http://darktable.sf.net/" xmlns:lr="http://ns.adobe.com/lightroom/1.0/"
   xmp:Rating="-1" darktable:history_end="4">
   <darktable:colorlabels><rdf:Seq><rdf:li>3</rdf:li></rdf:Seq></darktable:colorlabels>
   <darktable:history><rdf:Seq><rdf:li darktable:num="0"/></rdf:Seq></darktable:history>
   <lr:hierarchicalSubject><rdf:Bag><rdf:li>darktable|format|cr2</rdf:li></rdf:Bag></lr:hierarchicalSubject>
  </rdf:Description>
 </rdf:RDF>
</x:xmpmeta>"#;
        let sidecar = read(text).unwrap();
        assert_eq!(sidecar.metadata.flag, Flag::Reject);
        assert_eq!(sidecar.metadata.label, Some(ColorLabel::Blue));
        assert!(sidecar.metadata.keywords.is_empty() && sidecar.metadata.edits.is_none());
        assert_eq!(sidecar.foreign_edits, ["darktable"]);
        let text = write(Some(text), &info()).unwrap();
        assert!(text.contains("<rdf:li darktable:num=\"0\"/>"));
        assert_eq!(read(&text).unwrap().metadata, info());
    }

    #[test]
    fn test_unusable_files_are_refused() {
        for text in ["", "no XML", "<html/>", "<a><b></a>"] {
            assert!(read(text).is_err());
            assert!(write(Some(text), &info()).is_err());
        }
        let closed = r#"<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#"/>"#;
        assert!(write(Some(closed), &info()).is_err());
        // A byte order mark is common, and other prefixes are allowed.
        let unusual = format!(
            "\u{feff}{}",
            LIGHTROOM_FILE
                .replace("rdf:", "a:")
                .replace("xmlns:rdf", "xmlns:a")
        );
        let text = write(Some(&unusual), &info()).unwrap();
        assert_eq!(read(&text).unwrap().metadata, info());
    }
}

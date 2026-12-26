//! Extract foreign develop properties without interpreting their XML structure.
//!
//! Only top-level RDF properties are collected. Nested mask/curve structures are
//! marked as structured so the conservative mapper can report them instead of
//! treating them as scalar settings.

use lumenark_core::DevelopPropertyBag;
use roxmltree::{Document, Node};

use super::{CAMERA_RAW, LIGHTROOM};

const RDF: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";

/// Read canonical `crs:` and `lr:` properties from the top-level RDF descriptions.
pub(super) fn read_properties(document: &Document) -> Option<DevelopPropertyBag> {
    let rdf = document
        .descendants()
        .find(|node| node.has_tag_name((RDF, "RDF")))?;
    let mut bag = DevelopPropertyBag::default();
    for description in rdf
        .children()
        .filter(|node| node.has_tag_name((RDF, "Description")))
    {
        for attribute in description.attributes() {
            let Some(prefix) = prefix(attribute.namespace()) else {
                continue;
            };
            let value = attribute.value().trim();
            // Keep blank values so the mapper can distinguish an unset unknown
            // field from a malformed recognized numeric property.
            bag.insert(format!("{prefix}:{}", attribute.name()), value, false);
        }
        for child in description.children().filter(Node::is_element) {
            let Some(prefix) = prefix(child.tag_name().namespace()) else {
                continue;
            };
            let structured = child.children().any(|node| node.is_element());
            let value = child.text().unwrap_or_default().trim();
            bag.insert(
                format!("{prefix}:{}", child.tag_name().name()),
                value,
                structured,
            );
        }
    }
    bag.has_develop_properties().then_some(bag)
}

fn prefix(namespace: Option<&str>) -> Option<&'static str> {
    match namespace {
        Some(CAMERA_RAW) => Some("crs"),
        Some(LIGHTROOM) => Some("lr"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namespace_uris_duplicates_and_structures_are_retained() {
        let document = Document::parse(
            r#"<x:xmpmeta xmlns:x="adobe:ns:meta/">
 <rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
  <rdf:Description rdf:about=""
    xmlns:adobe="http://ns.adobe.com/camera-raw-settings/1.0/"
    xmlns:light="http://ns.adobe.com/lightroom/1.0/"
    adobe:Exposure2012="+0.5">
   <adobe:Contrast2012>20</adobe:Contrast2012>
   <adobe:MaskGroupBasedCorrections><rdf:Seq><rdf:li adobe:What="Correction"/></rdf:Seq></adobe:MaskGroupBasedCorrections>
   <light:hierarchicalSubject><rdf:Bag><rdf:li>Places|Italy</rdf:li></rdf:Bag></light:hierarchicalSubject>
  </rdf:Description>
  <rdf:Description rdf:about="" xmlns:adobe="http://ns.adobe.com/camera-raw-settings/1.0/"
    adobe:Exposure2012="1.0" />
 </rdf:RDF>
</x:xmpmeta>"#,
        )
        .unwrap();
        let bag = read_properties(&document).unwrap();
        assert_eq!(
            bag.values.get("crs:Exposure2012").map(String::as_str),
            Some("+0.5")
        );
        assert_eq!(
            bag.values.get("crs:Contrast2012").map(String::as_str),
            Some("20")
        );
        assert!(bag.duplicates.contains("crs:Exposure2012"));
        assert!(bag.structured.contains("crs:MaskGroupBasedCorrections"));
        assert!(bag.structured.contains("lr:hierarchicalSubject"));
    }

    #[test]
    fn blank_recognized_attributes_are_validated_and_unknown_blanks_are_unset() {
        let document = Document::parse(
            r#"<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
 <rdf:Description rdf:about=""
   xmlns:crs="http://ns.adobe.com/camera-raw-settings/1.0/"
   crs:ProcessVersion="6.7" crs:Exposure2012="" crs:FutureSetting=""
   crs:Contrast2012="20">
  <crs:Shadows2012/>
 </rdf:Description>
</rdf:RDF>"#,
        )
        .unwrap();
        let bag = read_properties(&document).unwrap();
        let outcome = lumenark_core::map_lightroom_global(
            &lumenark_core::EditGraph::new(lumenark_core::ImageId::default()),
            &bag,
        );
        assert_eq!(outcome.graph.base.light.contrast, 20.0);
        for property in ["crs:Exposure2012", "crs:Shadows2012"] {
            assert!(outcome.report.issues.iter().any(|issue| {
                issue.property == property
                    && issue.kind == lumenark_core::DevelopIssueKind::InvalidValue
            }));
        }
        assert!(
            !outcome
                .report
                .issues
                .iter()
                .any(|issue| { issue.property == "crs:FutureSetting" })
        );
    }

    #[test]
    fn metadata_only_lightroom_properties_do_not_make_a_develop_bag() {
        let document = Document::parse(
            r#"<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
 <rdf:Description rdf:about=""
   xmlns:crs="http://ns.adobe.com/camera-raw-settings/1.0/"
   xmlns:lr="http://ns.adobe.com/lightroom/1.0/"
   crs:RawFileName="a.png" crs:Version="15.4">
  <crs:FutureSetting/>
  <lr:hierarchicalSubject><rdf:Bag><rdf:li>Places|Italy</rdf:li></rdf:Bag></lr:hierarchicalSubject>
 </rdf:Description>
</rdf:RDF>"#,
        )
        .unwrap();
        assert!(read_properties(&document).is_none());
    }

    #[test]
    fn no_foreign_namespace_means_no_bag() {
        let document = Document::parse(
            r#"<rdf:RDF xmlns:rdf="http://www.w3.org/1999/02/22-rdf-syntax-ns#">
 <rdf:Description rdf:about="" xmlns:xmp="http://ns.adobe.com/xap/1.0/" xmp:Rating="4" />
</rdf:RDF>"#,
        )
        .unwrap();
        assert!(read_properties(&document).is_none());
    }
}

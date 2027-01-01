# Design

`Condition` in `library/contents.rs` already looks for each word in a list of texts of the photo. The maker, model, and
lens from the catalog join this list, so all users of `PhotoFilter.text` get the same result without a new setting.

Words are parts of a text, as everywhere in this search: "EOS R5" also finds an "EOS R50" and an "EOS R5 Mark II". The
menu compares complete names, for users who want only one of them.

Smart folders with words in their rule can contain more photos than before, because their rule searches cameras as well.
Nothing in the catalog changes.

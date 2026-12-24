# Design: Commercial Use of User Works

## 1. Separate software rights from output rights

Two independent concerns apply to every bundled third-party component:

1. **Software inclusion and distribution:** the existing Apache-2.0
   compatibility and copyleft policy governs Lumenark and the component itself.
2. **Commercial use of user output:** the component's license must allow works
   created, edited, or exported with it to be used and sold commercially.

Both checks are required. Permission for one does not establish permission for
the other. In particular, this change does not require commercial
redistribution rights for the software itself; that remains subject to the
existing distribution policy.

## 2. License review record

When a component is proposed, `docs/dependencies.md` SHALL record:

- the component and its author or source;
- the exact license and a link to the license or authoritative source;
- whether works created, edited, or exported with the component may be used and
  sold commercially;
- the software distribution terms under the existing project policy; and
- any attribution, share-alike, dynamic-linking, or other obligations.

If commercial use of the resulting works is prohibited or cannot be confirmed,
the component is not eligible for bundling or automatic download until its
licensing is clarified or a suitable alternative is selected.

## 3. Restrictions on commercial output

A component SHALL be rejected when its license prohibits or restricts
commercial use of the works produced with it. Non-commercial terms, including
CC BY-NC or CC BY-NC-SA where applicable, must be evaluated by their effect on
the resulting work rather than treated as a substitute for the separate
software distribution review.

Being free of charge, source-available, or used by another open-source
application does not by itself establish that users may sell their output.
Ambiguous output rights require clarification before inclusion.

## 4. AI model weights

Model weights have their own licenses, independent of the inference engine and
application code. A permissive license for inference code does not establish
that images produced with the weights may be sold.

Every model weight file included in the product or fetched automatically by
Lumenark therefore requires a specific commercial-output review. This policy
does not restrict a model that a user independently obtains and selects
locally; the user is responsible for that external model's terms.

## 5. Existing components

No existing component is removed by this documentation change. Existing
attribution, share-alike, and linking obligations remain in force. Future
license reviews must additionally record whether commercial use of the
resulting works is permitted.

## 6. Specification lifecycle

This change adds the requirement as a platform delta spec. After approval, the
change is archived and the requirement is merged into
`openspec/specs/platform/spec.md` according to the repository's OpenSpec
workflow.

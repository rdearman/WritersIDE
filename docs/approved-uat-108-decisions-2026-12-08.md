# Approved UAT 108 Requirements Clarification

**Approved:** 8 December 2026
**Status:** Normative requirements amendment. Its original implementation hold
was superseded by the author's later direction to continue the existing
approved development goal; implementation is now authorized within that goal.
**Scope:** Single-book manuscript hierarchy, cross-parent outline movement, hierarchical word budgets, custom metadata/compiler variables, and publication headings/TOC.

This amendment resolves the corresponding author questions in [the UAT Investigation and Remediation Plan](UAT_INVESTIGATION_AND_REMEDIATION_PLAN.md#11-author-clarification-needed-before-dependent-implementation). It supplements the approved v1.0 requirements. Where historical issue text, SRS addenda, engineering assumptions, tests, or the investigation report conflict with this amendment, this amendment takes precedence. It does not reduce any previously approved scope.

## HIER — Manuscript hierarchy and Parts

**Issues:** [#114](https://github.com/rdearman/WritersIDE/issues/114), [#111](https://github.com/rdearman/WritersIDE/issues/111), [#113](https://github.com/rdearman/WritersIDE/issues/113), [#89](https://github.com/rdearman/WritersIDE/issues/89), [#55](https://github.com/rdearman/WritersIDE/issues/55), [#20](https://github.com/rdearman/WritersIDE/issues/20)

“Part” is an author-chosen Section title, not a distinct structural type. Sections can be named Part One, Front Matter, Appendices, or anything else appropriate. A project has one selectable Book root. The valid parent/type matrix is:

| Parent | Section | Chapter | Scene |
|---|---:|---:|---:|
| Book | Yes | Yes | Yes |
| Section | Yes | Yes | Yes |
| Chapter | Yes | No | Yes |
| Scene | No | No | No |

Sections may nest recursively where the matrix permits. Scenes are leaves. Book, Section, and Chapter containers may contain their own prose; a container's prose precedes all descendant prose. Valid sibling types may be interleaved. The same validation rules govern create, insert, duplicate, move, bulk generation, import, budgets, analytics, and compilation. Invalid relationships must be rejected before persistent mutation. Existing identities, content, metadata, and associations must be preserved.

**Acceptance:** An author can create Sections as Parts, nest Sections under Chapters, and create Scenes below Book, Section, or Chapter. Every operation observes the matrix, and invalid parent/child combinations make no persistent change.

## MOVE — Cross-parent outline movement

**Issues:** [#111](https://github.com/rdearman/WritersIDE/issues/111), [#113](https://github.com/rdearman/WritersIDE/issues/113), [#114](https://github.com/rdearman/WritersIDE/issues/114), [#89](https://github.com/rdearman/WritersIDE/issues/89), [#55](https://github.com/rdearman/WritersIDE/issues/55)

Move Item Earlier/Later supports movement across valid parent boundaries; it is not limited to same-type siblings. For example, moving the last Chapter in one Section later may move it to become the first Chapter in the next Section. The reverse operation must work as well. Valid Section and Scene boundary moves are supported. Explicit **Move To…** remains available.

Movement preserves stable IDs, subtrees, prose and formatting, synopsis, metadata, entity associations, inclusion settings, and manual word-budget allocations. Destination branches expand as needed and the moved item remains visible and selected. Independent Outliner panes retain their own selection identities. Invalid relationships and cycles are rejected without mutation.

**Acceptance:** Test boundary moves in both directions for Chapter and valid Section/Scene cases; verify subtree and associated data, rendered destination/selection, persisted parent/order after save/reopen, and rejection of invalid/cyclic moves.

## BUDGET — Hierarchical planned word budgets

**Issues:** [#105](https://github.com/rdearman/WritersIDE/issues/105) (UAT104-005/UAT108-010), [#55](https://github.com/rdearman/WritersIDE/issues/55), [#68](https://github.com/rdearman/WritersIDE/issues/68), [#102](https://github.com/rdearman/WritersIDE/issues/102)

Book and applicable structural containers support hierarchical planned word targets. A child allocation is **Manual**, **Calculated**, or **Unallocated**. Equal allocation is the default. From a parent target, subtract all manual child targets, then distribute the remainder equally among eligible calculated children. Never overwrite manual targets. Recalculate derived targets when a parent target or child structure changes; support resetting a manual allocation to calculated; apply recursively; use deterministic integer rounding; report over-allocation without reducing manual targets. Actual word counts remain separate from planned values.

For a 52,000-word Section with 13 Chapters, initially calculate 4,000 per Chapter. If one Chapter is manually set to 8,000, distribute the remaining 44,000 across the other twelve: eight at 3,667 and four at 3,666, using deterministic ordering for remainders.

**Acceptance:** Authors can set a Book target and progressively allocate through Sections, Chapters, and Scenes, override individual targets, and retain reconciled calculated values after structural edits and reopen. Manual values survive recalculation; sums reconcile when eligible calculated children and remaining budget permit it; over-allocation is explicit.

## META — Custom structural metadata and compiler variables

**Issues:** [#112](https://github.com/rdearman/WritersIDE/issues/112), [#115](https://github.com/rdearman/WritersIDE/issues/115), [#68](https://github.com/rdearman/WritersIDE/issues/68), [#55](https://github.com/rdearman/WritersIDE/issues/55), [#93](https://github.com/rdearman/WritersIDE/issues/93)

Extend the existing metadata infrastructure to Book, Section, Chapter, and Scene; do not create a parallel metadata system. The single Book root exposes standard publication metadata and arbitrary author-defined name/value custom entries. Authors can add, edit, rename, and remove these entries. Applicable metadata at every structural level is available to inspectors, Outliner columns, filters, search, and analytics.

For custom **Book** metadata, the field name itself is the compiler variable key: a field named `cover-artist` with value `Alfred Artist` resolves `<$cover-artist>` to `Alfred Artist`. No separate variable mapping is required. Retain supported built-in variables. Resolve values from canonical Book metadata at compile time, preserve manuscript source, support custom fields across applicable output formats, and diagnose unresolved variables actionably. Series metadata does not authorize multi-book projects; that functionality remains deferred.

The standard Book publication fields requested in [#115](https://github.com/rdearman/WritersIDE/issues/115) are Title, Subtitle, Author, publication date/year, publisher imprint/details, ISBN, edition, copyright holder, rights statement, disclaimer, and Genre. Reuse the existing Project fields for Title, Author, and Genre. The remaining standard fields use the existing typed Book metadata definitions and values; they must not be stored in a parallel publication table. Their names are their corresponding variable keys (for example `<$sub-title>`, `<$publication-date>`, and `<$isbn>`). Project-specific author-defined fields remain available alongside them. Field defaults must be offered explicitly from Book Metadata rather than inserted as a side effect of opening an ordinary project.

**Acceptance:** Create `cover-artist=Alfred Artist`, use `<$cover-artist>` in title/copyright content, compile to the expected value, and confirm source and metadata persist after save/close/reopen. Also exercise fields on Section/Chapter/Scene in their applicable metadata views.

## PUB — Publication heading visibility and TOC inclusion

**Issues:** [#105](https://github.com/rdearman/WritersIDE/issues/105) (UAT104-010/UAT108-013), [#7](https://github.com/rdearman/WritersIDE/issues/7), [#53](https://github.com/rdearman/WritersIDE/issues/53), [#93](https://github.com/rdearman/WritersIDE/issues/93)

Named publication profiles have independent heading-visibility controls for Section, Chapter, and Scene titles. Each applicable item has a heading override: **Inherit** (default), **Show**, or **Hide**. TOC inclusion is a separate property. An author can therefore display a heading and include it in the TOC, display but omit it, hide the heading but retain a TOC entry, or hide both.

Heading visibility, TOC inclusion, and manuscript content inclusion are independent. Suppressing a heading must not exclude its prose or descendants, change ordering or word counts, remove metadata/associations, or mutate canonical manuscript source.

**Acceptance:** Configure a profile to show Chapter headings and suppress Section/Scene headings; exercise per-item overrides and each heading/TOC combination. Verify compiled structure and content/order without manuscript-source mutation.

## Implementation and verification boundary

These requirements are approved and normative. Their approval resolves design clarification only; it is **not** permission to start corrective implementation. Before implementation is separately authorized, reconcile the requirements into the project requirements register and relevant issue acceptance criteria. Automated checks, implementation claims, and human acceptance must remain distinct. Do not close the human acceptance gates based on automated evidence alone.

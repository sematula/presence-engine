# DocBook 5 structures for ActivityStreams content types

This note asks which DocBook 5 root and child combinations would effectively represent ActivityStreams content types, if a rich XML document were used as a stored or published content document. Presence federates Article and Note today. HTML in ActivityStreams `content` is the default wire representation. Storage and wire representation stay distinct. Presence does not require DocBook. Mapping suggestions in this note are **[proposal]**. They are not Presence requirements.

Local project facts used only as context: Presence stores article and note bodies as Markdown `source` and HTML `content`. fedblog stores ingested Articles as DocBook `article` and Notes as a small non-DocBook `<note><content>…</content></note>` document. Which ingested objects become DocBook articles versus a note schema is an open fedblog research question (`fedblog/docs/representation-and-projection.md`). fedblog’s page-profile research (`fedblog/docs/research/psp-page-schema.md`) is a local finding, not a Presence requirement. The current fedblog seed is a DocBook 5.2 `article` (`fedblog/fixtures/hello.xml`).

Tags used in this file:

- **[spec]**: normative schema or specification text. Section, schema file, or anchor follows it.
- **[guide]**: official DocBook documentation, principally *DocBook 5.2: The Definitive Guide*.
- **[de-facto]**: common usage in a project’s own documentation or source.
- **[proposal]**: a mapping suggestion for this research. It is not spec text.

## Revision read

Read on 24 December 2026. Every remote source below was fetched with `curl` over HTTPS on that date. HTML and XML were converted to text for reading. RELAX NG compact syntax and Schematron were read as published.

| Source | Revision / date | Status |
| --- | --- | --- |
| [DocBook Version 5.1](https://docs.oasis-open.org/docbook/docbook/v5.1/os/docbook-v5.1-os.html) | OASIS Standard, 22 November 2016. HTTP `Last-Modified` of the HTML is 5 April 2026 (OASIS hosting). | Normative prose. `DB51 §`. |
| [DocBook 5.1 PDF](https://docs.oasis-open.org/docbook/docbook/v5.1/os/docbook-v5.1-os.pdf) | Same OASIS Standard. | Fetched. |
| [DocBook 5.1 CS01](https://docs.oasis-open.org/docbook/docbook/v5.1/cs01/docbook-v5.1-cs01.html) | Committee Specification 01, 11 November 2015. | Superseded by the 5.1 OASIS Standard. Used only to confirm schema artifact names. |
| [DocBook 5.1 RELAX NG](https://docs.oasis-open.org/docbook/docbook/v5.1/os/schemas/rng/docbook.rnc) and [Schematron](https://docs.oasis-open.org/docbook/docbook/v5.1/os/schemas/sch/docbook.sch) | OASIS Standard package, 22 November 2016. Header: “DocBook Version 5.1 / OASIS Standard / 22 November 2016”. | Normative schema. |
| [DocBook 5.1 assembly RELAX NG](https://docs.oasis-open.org/docbook/docbook/v5.1/os/schemas/rng/assembly.rnc) | Same package. | Normative assembly schema. |
| [The DocBook Schema Version 5.2](https://docs.oasis-open.org/docbook/docbook/v5.2/os/docbook-v5.2-os.html) | OASIS Standard, 06 February 2024. Directory listing dates the `os/` artifacts 06 February 2024. | Normative prose. `DB52 §`. |
| [DocBook 5.2 RELAX NG](https://docs.oasis-open.org/docbook/docbook/v5.2/os/rng/docbook.rnc) and [Schematron](https://docs.oasis-open.org/docbook/docbook/v5.2/os/sch/docbook.sch) | OASIS Standard package. HTTP `Last-Modified` of `docbook.rnc` is 5 April 2026. The grammar file header still says “DocBook V5.2CR5”. Treat the OASIS package URL and the prose specification date as the version. | Normative schema. |
| [DocBook 5.2 assembly RELAX NG](https://docs.oasis-open.org/docbook/docbook/v5.2/os/rng/assembly.rnc) | Same package. Header: “DocBook Assembly V5.2CR5”. | Normative assembly schema. |
| [DocBook 5.2 directory](https://docs.oasis-open.org/docbook/docbook/v5.2/) | Lists `csd01/`, `cs01/`, `os/`, and latest-stage files dated 06 February 2024. | Index. |
| [The DocBook Schema Version 5.0](https://docs.oasis-open.org/docbook/specs/docbook-5.0-spec-os.html) | OASIS Standard, 1 November 2009. | Normative prose for 5.0. `DB50 §`. |
| [DocBook 5.1.1](https://docs.oasis-open.org/docbook/docbook/v5.1.1/docbook-v5.1.1.html) | Committee Specification Draft 01, 09 June 2021. | Not an OASIS Standard. Pointer only. |
| [DocBook 5.2: The Definitive Guide](https://tdg.docbook.org/tdg/5.2/) | Version 5.2.19 for DocBook 5.2. Updated 13 September 2024. HTTP `Last-Modified` 7 March 2026. | Official guide. `TDG52`. |
| [DocBook 5.1: The Definitive Guide](https://tdg.docbook.org/tdg/5.1/) | HTTP `Last-Modified` 30 November 2025. | Official guide for 5.1. `TDG51`. |
| [docbook.org](https://docbook.org/) and [docs](https://docbook.org/docs/) | `dc.modified` 2026-05-25. | Community site after TC closure. |
| [docbook.org namespaces](https://docbook.org/ns/) and [schemas](https://docbook.org/schemas/docbook/) | Fetched 24 December 2026. Schemas page names DocBook 5.2 as the current standard and DocBook 5.2.1 (19 March 2026) as a later community release. | Community publication facts. |
| [Activity Vocabulary](https://www.w3.org/TR/activitystreams-vocabulary/) | W3C Recommendation, 23 May 2017. HTTP `Last-Modified` 21 May 2017. REC URI also fetched. | Normative. `AS2V §`. |
| [Activity Streams 2.0 Core](https://www.w3.org/TR/activitystreams-core/) | W3C Recommendation, 23 May 2017. HTTP `Last-Modified` 21 May 2017. | Normative. `AS2C §`. |
| [ActivityPub §3.3](https://www.w3.org/TR/activitypub/#the-source-property) | W3C Recommendation, 23 January 2018. HTTP `Last-Modified` of `/TR/activitypub/` is 16 February 2022. | Normative. `AP §3.3`. |
| [ActivityPub Miscellaneous Terms](https://swicg.github.io/miscellany/) | SocialCG report, `CG-FINAL`, publish date 28 August 2026. HTTP `Last-Modified` 2 September 2026. | Non-normative report. Documents `Hashtag`. |
| [Linux kernel: Using Sphinx](https://www.kernel.org/doc/html/latest/doc-guide/sphinx.html) | Page identifies kernel documentation 7.4.0. | De-facto: current kernel docs are reStructuredText, not DocBook. |
| [FreeBSD FDP Primer, structure](https://docs.freebsd.org/en/books/fdp-primer/structure/) | Last modified 18 June 2026. | De-facto: current FreeBSD books and articles are AsciiDoc. |
| [FreeBSD FDP Primer, Rosetta Stone](https://docs.freebsd.org/en/books/fdp-primer/rosetta/) | Same primer. | De-facto comparison of DocBook and AsciiDoc markup. |
| [Asciidoctor DocBook backend](https://docs.asciidoctor.org/asciidoctor/latest/docbook-backend/) | Fetched 24 December 2026. | De-facto converter. Default output is DocBook 5.0 `article`. |
| [Pandoc MANUAL](https://pandoc.org/MANUAL.html) | HTTP `Last-Modified` 17 December 2026. | De-facto: writers `docbook`/`docbook4` and `docbook5`. |
| [Pandoc DocBook writer](https://raw.githubusercontent.com/jgm/pandoc/main/src/Text/Pandoc/Writers/DocBook.hs) and [default.docbook5 template](https://raw.githubusercontent.com/jgm/pandoc-templates/master/default.docbook5) | Fetched 24 December 2026. Template root is `article` with `version="5.0"`. | De-facto writer. |
| [xmlto](https://pagure.io/xmlto) | Pagure static archive; page says pagure.io was sunset in 2026. | De-facto converter frontend for DocBook. |
| [dblatex manual](https://dblatex.sourceforge.net/doc/manual/index.html) | User manual v0.3.9. | De-facto DocBook-to-LaTeX publisher. |
| [GNOME Documentation Project wiki](https://wiki.gnome.org/DocumentationProject) | Page states the wiki is retired. | De-facto: GNOME rewrote application help from DocBook into Mallard. |
| [Simplified DocBook](https://docbook.org/schemas/simplified/) and [Publishers](https://docbook.org/schemas/publishers/) | Community pages. Simplified 5.2.1 and Publishers 5.2.1 named. | Community subsets, not OASIS Standards. |

Local files read: `presence/docs/representation-and-projection.md`, `presence/docs/architecture-direction.md` (storage and representation), `presence/GLOSSARY.md`, `presence/docs/research/activitypub-specifications.md`, `fedblog/fixtures/hello.xml`, `fedblog/docs/research/psp-page-schema.md`, `fedblog/docs/representation-and-projection.md`.

Sources that could not be fetched, or that returned a challenge page, are listed at the end.

## Summary

- DocBook 5.0, 5.1, and 5.2 are general-purpose XML schemas in namespace `http://docbook.org/ns/docbook`. From 5.0 the normative definition is RELAX NG plus Schematron. A conformant document must be valid against both ([DB50 §4](https://docs.oasis-open.org/docbook/specs/docbook-5.0-spec-os.html), [DB51 §4](https://docs.oasis-open.org/docbook/docbook/v5.1/os/docbook-v5.1-os.html#s.conformance), [DB52 §3](https://docs.oasis-open.org/docbook/docbook/v5.2/os/docbook-v5.2-os.html)).
- The 5.1 and 5.2 RELAX NG `start` patterns admit many roots, including `article`, `book`, `chapter`, `section`, `topic`, `para`, `note`, `mediaobject`, `figure`, `address`, `personblurb`, and `refentry`. A root must carry `version` ([DB50 §2.5](https://docs.oasis-open.org/docbook/specs/docbook-5.0-spec-os.html), [5.2 Schematron “Root must have version”](https://docs.oasis-open.org/docbook/docbook/v5.2/os/sch/docbook.sch)). Schema-valid as a root is a wider set than the roots publishers treat as documents.
- `article` is the usual root for a standalone written work. `book` is the usual root for a multi-chapter narrative. `chapter` is a book component that the schema also allows as a root. `topic` (5.1+) is a narrative-neutral unit for assembly. `refentry` is a man-page-style reference page ([TDG52 ch. 2](https://tdg.docbook.org/tdg/5.2/ch02.html), [TDG52 topic](https://tdg.docbook.org/tdg/5.2/topic.html)).
- ActivityStreams Object types that can reasonably be stored or published as content documents are Article, Note, Page, Image, Video, Audio, Document, Event, Place, Profile, Relationship, and Tombstone. Collection and OrderedCollection are collection structures. Mention is a Link type. Hashtag is a tag type documented outside the 2017 Vocabulary Recommendation ([AS2V §3.3](https://www.w3.org/TR/activitystreams-vocabulary/#object-types), [Miscellany](https://swicg.github.io/miscellany/)).
- Strongest DocBook fits, as mapping suggestions only: AS Article → `article`; AS Page → `article`; AS Note → short `article` or root `para`/`simpara`; AS Image/Video/Audio → `article` or `figure` wrapping `mediaobject`; AS Document → `article` with `mediaobject` or a URI; AS Profile → `article` whose body is `person` metadata; AS Place → `article` containing `address`. Event, Relationship, Tombstone, Link, Collection, Mention, and Hashtag have no natural DocBook document shape.
- False friends: DocBook `note` is an admonition. DocBook `article` is a technical-document component, not the ActivityStreams Article type. DocBook `topic` is a documentation module. `simplesect` is a terminal section. `para` is a paragraph that the schema nevertheless allows as a root.
- DocBook has no elements named for ActivityStreams notes, events, places as objects, profiles, relationships, or tombstones. Conference metadata (`confgroup`) describes a conference for which a document was written. `address` is a postal address. `person` is bibliographic metadata and is not a document root.

## 1. DocBook 5 specification overview

### 1.1 Versions

[DB50 Abstract](https://docs.oasis-open.org/docbook/specs/docbook-5.0-spec-os.html) **[spec]**: DocBook is a general purpose XML schema. Version 5.0 (OASIS Standard, 1 November 2009) is a complete rewrite in RELAX NG. The RELAX NG schema is the normative schema. W3C XML Schema and a DTD were also provided for 5.0.

[DB51 Abstract](https://docs.oasis-open.org/docbook/docbook/v5.1/os/docbook-v5.1-os.html) **[spec]**: Version 5.1 (OASIS Standard, 22 November 2016) introduces assemblies for topic-oriented authoring and addresses bugs and feature requests. The RELAX NG Schema is the normative schema.

[DB52 §1](https://docs.oasis-open.org/docbook/docbook/v5.2/os/docbook-v5.2-os.html) **[spec]**: Version 5.2 (OASIS Standard, 06 February 2024) is an update of the DocBook XML schema. Starting with V5.0, DocBook is normatively available as a RELAX NG Schema with some additional Schematron assertions. 5.2 supersedes 5.1. The 5.2 prose also names *The DocBook Schema Version 5.1.1* as related work; the fetched 5.1.1 page is Committee Specification Draft 01, 09 June 2021, not an OASIS Standard.

[docbook.org](https://docbook.org/) **[de-facto]**: DocBook development under OASIS ended with closure of the DocBook Technical Committee in September 2024. [docbook.org schemas](https://docbook.org/schemas/docbook/) names DocBook 5.2 (6 February 2024) as the current standard and DocBook 5.2.1 (19 March 2026) as a later community release on `cdn.docbook.org`. This note treats the OASIS 5.2 Standard as the specification. The 5.2.1 community files were not fetched.

### 1.2 Namespace, schema, conformance

[docbook.org namespaces](https://docbook.org/ns/) **[guide]**: Starting with DocBook V5.0, DocBook is in namespace `http://docbook.org/ns/docbook`. Historically DocBook was in no namespace. The 5.0, 5.1, and 5.2 specifications declare that namespace ([DB50](https://docs.oasis-open.org/docbook/specs/docbook-5.0-spec-os.html), [DB51](https://docs.oasis-open.org/docbook/docbook/v5.1/os/docbook-v5.1-os.html), [DB52](https://docs.oasis-open.org/docbook/docbook/v5.2/os/docbook-v5.2-os.html)).

[DB51 §2.1](https://docs.oasis-open.org/docbook/docbook/v5.1/os/docbook-v5.1-os.html#s.distribution) **[spec]** lists the 5.1 artifacts: `docbook.rnc`, `assembly.rnc`, `dbits.rnc`, `docbookxi.rnc`, matching Schematron files, `catalog.xml`, and `docbook.nvdl`. [DB52 “Additional artifacts”](https://docs.oasis-open.org/docbook/docbook/v5.2/os/docbook-v5.2-os.html) lists RELAX NG under `os/rng/`, Schematron under `os/sch/`, catalog, and NVDL. 5.2 adds XInclude-enabled `assemblyxi` and `dbitsxi` ([DB52 §1.1](https://docs.oasis-open.org/docbook/docbook/v5.2/os/docbook-v5.2-os.html)).

[DB52 §3](https://docs.oasis-open.org/docbook/docbook/v5.2/os/docbook-v5.2-os.html) **[spec]**: a conformant DocBook V5.2 document must be valid according to both the grammar and the assertions. The reference documentation describes additional constraints and processing expectations. A conformant document should respect those constraints. [DB51 §4](https://docs.oasis-open.org/docbook/docbook/v5.1/os/docbook-v5.1-os.html#s.conformance) states the same pair of grammar and assertions, and points at the 5.1 Definitive Guide for processing expectations.

[DB52 §2](https://docs.oasis-open.org/docbook/docbook/v5.2/os/docbook-v5.2-os.html) **[spec]**: if a discrepancy exists between a normative plain-text schema file and the prose narrative, the plain text file prevails.

### 1.3 Changes that matter for document structure

[DB50 §2.1–2.5](https://docs.oasis-open.org/docbook/specs/docbook-5.0-spec-os.html) **[spec]**:

- `*info` wrappers (`articleinfo`, `bookinfo`, and the rest) were replaced by a single `info` element.
- Titles became required on articles and other large structures.
- A `version` attribute must be present on the document element. Mixing versions is allowed; `version` may also appear on other elements.
- `ulink` was replaced by ubiquitous linking (`link` with `xlink:href`).
- `corpauthor` was replaced by `orgname` and updated `author` / `editor` / `othercredit` models.
- `graphic`, `inlinegraphic`, and related elements were removed in favor of `mediaobject` and `inlinemediaobject`.
- `isbn`, `issn`, and `pubsnumber` were replaced by `biblioid`.
- `beginpage` was removed.

[DB51 Appendix B](https://docs.oasis-open.org/docbook/docbook/v5.1/os/docbook-v5.1-os.html#s.51) **[spec]**: 5.1 adds assemblies. Topics can be written as independent units. An assembly file describes which topics are used, what relationships exist, and what linear order is imposed. [DB52 §2.1](https://docs.oasis-open.org/docbook/docbook/v5.2/os/docbook-v5.2-os.html) **[spec]**: topics can be written using the specific `topic` element as well as other hierarchical elements such as `chapter`, `appendix`, and `section`.

[DB52 §1.1](https://docs.oasis-open.org/docbook/docbook/v5.2/os/docbook-v5.2-os.html) **[spec]** and [TDG52 preface](https://tdg.docbook.org/tdg/5.2/ch00-online.html) **[guide]**: 5.2 adds programming synopsis elements, the `danger` admonition, `formalgroup`, transclusion fixup attributes, a `class` attribute on sectioning elements, `meta` in `info`, and XInclude-enabled assembly and BITS schemas. Those changes do not add document types for social objects.

### 1.4 Allowed document roots

The normative list of roots is the RELAX NG `start` pattern, not the shorter list in the Definitive Guide’s introductory chapter.

[5.2 `docbook.rnc` `start`](https://docs.oasis-open.org/docbook/docbook/v5.2/os/rng/docbook.rnc) **[spec]** allows:

- `set`, `book`, divisions (`part`, `reference`), components (`dedication`, `acknowledgements`, `preface`, `chapter`, `appendix`, `article`, `colophon`), navigation components (`glossary`, `bibliography`, `index`, `toc`), `section`, and `para`.
- `abstract`, media content (`videoobject`, `audioobject`, `imageobject`, `textobject`, `imageobjectco`), `audiodata`, `imagedata`, `textdata`, `videodata`, `caption`, publishing blocks (`sidebar`, `blockquote`, `address`, `epigraph`), `formalgroup`, formal blocks (`example`, `figure`, `table`, `equation`), informal blocks, `formalpara`, `inlinemediaobject`, lists, `legalnotice`, verbatim blocks, graphic blocks (`mediaobject`, `screenshot`), `personblurb`, `revhistory`, `simpara`, `step`, `stepalternatives`, and `info`.
- `partintro`, `simplesect`, `annotation`, `sect1`–`sect5`, `refentry` and reference sections, glossary divisions, bibliography divisions, index divisions, TOC divisions, `task` parts, `qandaset` parts, admonitions including `note`, and `topic`.

[5.1 `docbook.rnc` `start`](https://docs.oasis-open.org/docbook/docbook/v5.1/os/schemas/rng/docbook.rnc) **[spec]** is the same list except that 5.1 does not include `db.wrapper.blocks` or `db.info` in `start`. 5.1 already includes `para`, `topic`, admonitions, and media.

[5.2 Schematron](https://docs.oasis-open.org/docbook/docbook/v5.2/os/sch/docbook.sch) **[spec]** asserts `@version` when those elements are the root, including `/db:article`, `/db:para`, `/db:note`, `/db:topic`, `/db:mediaobject`, `/db:figure`, `/db:address`, and `/db:personblurb`. [5.1 `docbook.rnc`](https://docs.oasis-open.org/docbook/docbook/v5.1/os/schemas/rng/docbook.rnc) embeds the same “Root must have version” assertions in the grammar.

[TDG52 ch. 2, “Roots”](https://tdg.docbook.org/tdg/5.2/ch02.html#roots) **[guide]** still lists the DocBook V5.0 roots: `acknowledgements`, `appendix`, `article`, `bibliography`, `book`, `chapter`, `colophon`, `dedication`, `glossary`, `index`, `para`, `part`, `preface`, `refentry`, `reference`, `refsect1`–`refsect3`, `refsection`, `sect1`–`sect5`, `section`, `set`, `setindex`, and `toc`. The same paragraph says that with V5.1 the technical committee may take the position that any element that can contain an `info` wrapper can be a document element. The published 5.1 and 5.2 schemas already admit a much wider `start` set, including `para`. `person` is not in `start`. `assembly` is a root of the separate assembly schema, not of `docbook.rnc` ([5.2 `assembly.rnc` `start`](https://docs.oasis-open.org/docbook/docbook/v5.2/os/rng/assembly.rnc): `assembly`, `structure`, `resources`, `relationships`, `transforms`, `module`).

## 2. Common usages

[TDG52 ch. 2](https://tdg.docbook.org/tdg/5.2/ch02.html) **[guide]**: a `book` is probably the most common top-level element. A typical book has `info`, optional prefaces, chapters, appendixes, and often bibliography, glossary, index, and colophon. `chapter`, `preface`, and `appendix` share a component body: title, blocks, then sections. For documents smaller than a book, such as journal articles, white papers, or technical notes, `article` is frequently the most logical starting point. The body of an article is essentially the same as the body of a chapter. A `refentry` is a reference page, historically a UNIX man page.

[TDG52 article](https://tdg.docbook.org/tdg/5.2/article.html) **[guide]**: `article` is a general-purpose container. Its `class` values include `faq`, `journalarticle`, `productsheet`, `specification`, `techreport`, and `whitepaper`. Parents of `article` are `book`, `part`, and `set`. An article may also stand alone as a root.

[TDG52 topic](https://tdg.docbook.org/tdg/5.2/topic.html) **[guide]**: `topic` is a general-purpose container designed to be semantically neutral with respect to any narrative flow. Topics are most often associated with topic-oriented authoring ([TDG52 ch. 6](https://tdg.docbook.org/tdg/5.2/ch06.html)). Parents of `topic` are `appendix`, `book`, `chapter`, and `part`. The schema also allows `topic` as a root.

[TDG52 refentry](https://tdg.docbook.org/tdg/5.2/refentry.html) **[guide]**: a `refentry` is an appropriate wrapper for any small unit of reference documentation describing a single topic. Canonical examples are programming language functions and user commands.

[Simplified DocBook](https://docbook.org/schemas/simplified/) **[de-facto]**: a community subset, not a Technical Committee product. Documents in the subset must be legal DocBook. The subset is for single documents (articles, white papers); there is no need for books or sets, just articles.

[Publishers](https://docbook.org/schemas/publishers/) **[de-facto]**: a customization of DocBook for non-technical publishing.

[Asciidoctor DocBook backend](https://docs.asciidoctor.org/asciidoctor/latest/docbook-backend/) **[de-facto]**: Asciidoctor’s `docbook` / `docbook5` converter emits DocBook 5. The published example is a root `article` in `http://docbook.org/ns/docbook` with `version="5.0"`, `info`/`title`, `simpara`, and `section`. The page states that the converter produces output compliant with the DocBook 5.0 specification.

[Pandoc MANUAL](https://pandoc.org/MANUAL.html) **[de-facto]** lists writers `docbook` or `docbook4`, and `docbook5`. The [default.docbook5 template](https://raw.githubusercontent.com/jgm/pandoc-templates/master/default.docbook5) **[de-facto]** wraps the body in `article` with `version="5.0"`, `info`/`title`, optional `authorgroup`, and optional `date`. The [writer source](https://raw.githubusercontent.com/jgm/pandoc/main/src/Text/Pandoc/Writers/DocBook.hs) maps header levels to `part`, `chapter`, `section`, or `simplesect` according to `--top-level-division`.

[FreeBSD FDP Primer](https://docs.freebsd.org/en/books/fdp-primer/structure/) **[de-facto]**: current FreeBSD books and articles are written in AsciiDoc. Each book uses AsciiDoc doctype `book`. Articles are organized as an AsciiDoc article. The [Rosetta Stone](https://docs.freebsd.org/en/books/fdp-primer/rosetta/) still tabulates DocBook equivalents (`para`, `sect1`, `link`). Current FreeBSD authoring is AsciiDoc; DocBook remains the comparison vocabulary.

[Linux kernel documentation](https://www.kernel.org/doc/html/latest/doc-guide/sphinx.html) **[de-facto]**: the kernel uses Sphinx to generate documentation from reStructuredText under `Documentation/`. Current kernel documentation is not a DocBook corpus.

[GNOME Documentation Project wiki](https://wiki.gnome.org/DocumentationProject) **[de-facto]**: the project rewrote application help from DocBook into Mallard. The wiki page states that the site is retired.

[xmlto](https://pagure.io/xmlto) **[de-facto]**: a shell frontend that converts DocBook (and other formats) to HTML, PDF, man, and related outputs.

[dblatex](https://dblatex.sourceforge.net/doc/manual/index.html) **[de-facto]**: converts DocBook to LaTeX, DVI, PostScript, and PDF, including publishing a set of books.

Publican documentation URLs returned bot-challenge pages or 404; Publican usage is not cited from a fetched primary page. An O’Reilly publisher workflow page was not fetched. OASIS 5.1 `examples/` returned 404.

## 3. Structural inventory

Citations in this section are the 5.2 RELAX NG grammar and the 5.2 Definitive Guide unless noted. Title placement follows `db._info.title.req`: either a direct `title` child, or `title` inside `info` ([5.2 `docbook.rnc`](https://docs.oasis-open.org/docbook/docbook/v5.2/os/rng/docbook.rnc)).

### 3.1 `article`

[5.2 `db.article`](https://docs.oasis-open.org/docbook/docbook/v5.2/os/rng/docbook.rnc) **[spec]**: required title (direct or in `info`); optional navigation components; then either one or more blocks optionally followed by sections, or sections; then optional navigation components. [TDG52 article](https://tdg.docbook.org/tdg/5.2/article.html) **[guide]**: children include `title`, `subtitle`, `info`, `para`, `simpara`, `section`, `simplesect`, `sect1`, `mediaobject`, `figure`, `blockquote`, `note`, `bibliography`, `appendix`, `refentry`, and others. If `article` is the root, it must have `version`.

Typical children for a content document: `title` or `info`, then `para` / `section`, optional `abstract` inside `info`, optional `mediaobject` or `figure`.

### 3.2 `book`, `set`, `part`, `chapter`

[5.2 `db.book`](https://docs.oasis-open.org/docbook/docbook/v5.2/os/rng/docbook.rnc) **[spec]**: `info`, then navigation components, components, divisions, or one or more `topic` elements. [TDG52 book](https://tdg.docbook.org/tdg/5.2/book.html) **[guide]**: a complete book; parent is `set`.

[TDG52 set](https://tdg.docbook.org/tdg/5.2/set.html) **[guide]**: a collection of books; nothing else can contain a `set` except another `set`.

[TDG52 chapter](https://tdg.docbook.org/tdg/5.2/chapter.html) **[guide]**: a chapter of a book; parents `book` and `part`. Schema `start` also allows `chapter` as a root, with required title.

[TDG52 part](https://tdg.docbook.org/tdg/5.2/part.html) **[guide]**: divisions of a book; parent `book`.

### 3.3 `section`, `simplesect`, `topic`

[TDG52 section](https://tdg.docbook.org/tdg/5.2/section.html) **[guide]**: recursive sectioning. Parents include `article`, `chapter`, `section`, and `topic`. Required title. Schema allows `section` as a root.

[TDG52 simplesect](https://tdg.docbook.org/tdg/5.2/simplesect.html) **[guide]**: a section with no subdivisions. Required title. Schema allows `simplesect` as a root. [TDG52 ch. 2](https://tdg.docbook.org/tdg/5.2/ch02.html) **[guide]**: `simplesect` does not occur in the table of contents.

[5.2 `db.topic`](https://docs.oasis-open.org/docbook/docbook/v5.2/os/rng/docbook.rnc) **[spec]**: required title; optional navigation components; blocks and/or sections. Present from 5.1.

### 3.4 `para`, `simpara`, `formalpara`

[TDG52 para](https://tdg.docbook.org/tdg/5.2/para.html) **[guide]**: a paragraph. It may contain almost all inlines and most block elements. Sectioning and higher-level structural elements are excluded. Optional `info` with title forbidden. Schema allows `para` as a root.

[TDG52 simpara](https://tdg.docbook.org/tdg/5.2/simpara.html) **[guide]**: a paragraph that contains only text and inline markup.

[TDG52 formalpara](https://tdg.docbook.org/tdg/5.2/formalpara.html) **[guide]**: a paragraph with a title.

### 3.5 `info` and bibliographic children

[TDG52 info](https://tdg.docbook.org/tdg/5.2/info.html) **[guide]**: meta-information about the containing element. Children include `title`, `subtitle`, `abstract`, `author`, `authorgroup`, `pubdate`, `date`, `copyright`, `legalnotice`, `keywordset`, `subjectset`, `revhistory`, `releaseinfo`, `mediaobject`, `cover`, `confgroup`, `bibliorelation`, `bibliocoverage`, `address`, and `meta` (5.2). `info` may itself be a 5.2 root.

[TDG52 abstract](https://tdg.docbook.org/tdg/5.2/abstract.html) **[guide]**: a summary. [TDG52 author](https://tdg.docbook.org/tdg/5.2/author.html) **[guide]**: author of the current document or of a bibliographic entry. [TDG52 pubdate](https://tdg.docbook.org/tdg/5.2/pubdate.html) **[guide]**: date of publication; content may be a date, dateTime, gYearMonth, gYear, or text. [TDG52 date](https://tdg.docbook.org/tdg/5.2/date.html) **[guide]**: identifies a date; DocBook does not specify the format. [TDG52 keywordset](https://tdg.docbook.org/tdg/5.2/keywordset.html) **[guide]**: freely chosen keywords. [TDG52 subjectset](https://tdg.docbook.org/tdg/5.2/subjectset.html) **[guide]**: terms from a controlled vocabulary.

### 3.6 Media

[5.2 `db.mediaobject`](https://docs.oasis-open.org/docbook/docbook/v5.2/os/rng/docbook.rnc) **[spec]**: optional `info`, optional `alt`, one or more of `videoobject` / `audioobject` / `imageobject` / `textobject` / `imageobjectco`, optional `caption`. [TDG52 mediaobject](https://tdg.docbook.org/tdg/5.2/mediaobject.html) **[guide]**: a set of alternative media objects; exactly one is selected and rendered. `imagedata`, `videodata`, and `audiodata` point at external data, typically with `fileref` ([TDG52 imagedata](https://tdg.docbook.org/tdg/5.2/imagedata.html)).

[TDG52 figure](https://tdg.docbook.org/tdg/5.2/figure.html) **[guide]**: a formal figure, generally an illustration, with a title. [TDG52 informalfigure](https://tdg.docbook.org/tdg/5.2/informalfigure.html) **[guide]**: a figure without a title. Schema `start` includes `figure` via `db.formal.blocks`.

### 3.7 Admonitions, quotations, asides

[TDG52 note](https://tdg.docbook.org/tdg/5.2/note.html) **[guide]**: a note is an admonition set off from the main text. DocBook makes no assertion that `caution` implies equipment harm or that `warning` implies personal harm. [5.2 Schematron](https://docs.oasis-open.org/docbook/docbook/v5.2/os/sch/docbook.sch) **[spec]**: admonitions must not nest. [5.2 `db.admonition.contentmodel`](https://docs.oasis-open.org/docbook/docbook/v5.2/os/rng/docbook.rnc) **[spec]**: optional title, then one or more blocks.

[TDG52 blockquote](https://tdg.docbook.org/tdg/5.2/blockquote.html) **[guide]**: a quotation set off from the main text. [TDG52 sidebar](https://tdg.docbook.org/tdg/5.2/sidebar.html) **[guide]**: a short piece of text presented outside the narrative flow.

### 3.8 People, addresses, conferences

[TDG52 person](https://tdg.docbook.org/tdg/5.2/person.html) **[guide]**: a person and associated metadata. Required `personname`; optional `address`, `affiliation`, `email`, `personblurb`, `uri`. Parents are inline and bibliographic contexts. `person` is not a document root.

[TDG52 personblurb](https://tdg.docbook.org/tdg/5.2/personblurb.html) **[guide]**: a short description of a person. Schema allows `personblurb` as a root.

[TDG52 address](https://tdg.docbook.org/tdg/5.2/address.html) **[guide]**: a real-world address, generally a postal address. Children include `street`, `city`, `state`, `postcode`, `country`, `phone`, `fax`, `email`, `uri`, `personname`, `orgname`. Schema allows `address` as a root.

[TDG52 confgroup](https://tdg.docbook.org/tdg/5.2/confgroup.html) **[guide]**: wrapper for document meta-information about a conference for which a document was written: `conftitle`, `confdates`, `confnum`, `confsponsor`, `address`.

### 3.9 Other structures checked

Present in 5.2: `qandaset`, `procedure`, `task`, `bibliography`, `bibliolist`, `glossary`, `index`, `annotation`, `remark` (formerly `comment`), `link`, `xref`, `olink`, `bibliorelation`, `bibliocoverage`, `bibliosource`, `cover`, `legalnotice`, `copyright`, `revhistory`.

Absent from 5.2, confirmed by missing TDG pages and by 5.0 removals: `ulink` (replaced by `link`), `comment` (replaced by `remark`), `beginpage`, `endpage`, `corpauthor`. No DocBook element is named `event`, `place`, `profile`, `tombstone`, or `hashtag`. `itermset` exists as an index-term set, not as a social tag list.

## 4. ActivityStreams content types inventory

[AS2C §4.1](https://www.w3.org/TR/activitystreams-core/#object) **[spec]**: Object is the primary base type. All properties are optional, including `id` and `type`. Shared properties include `attachment`, `attributedTo`, `content`, `name`, `endTime`, `generator`, `icon`, `image`, `inReplyTo`, `location`, `preview`, `published`, `replies`, `startTime`, `summary`, `tag`, `updated`, `url`, `mediaType`, and `duration`.

[AS2V §3.3](https://www.w3.org/TR/activitystreams-vocabulary/#object-types) **[spec]** lists Object types Article, Audio, Document, Event, Image, Note, Page, Place, Profile, Relationship, Tombstone, and Video. Link types include Mention.

| Type | Spec definition | Typical properties |
| --- | --- | --- |
| Object | Describes an object of any kind. Base type for most other kinds ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-object)). | The Object property set above. |
| Link | Indirect, qualified reference to a resource identified by a URL. Disjoint with Object ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-link)). | `href`, `rel`, `mediaType`, `name`, `hreflang`, `height`, `width`, `preview`. |
| Article | Any kind of multi-paragraph written work ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-article)). | Inherits Object. Example uses `name`, HTML `content`, `attributedTo`. |
| Note | A short written work typically less than a single paragraph in length ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-note)). | Inherits Object. Example uses `name` and `content`. |
| Document | A document of any kind ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-document)). | Inherits Object. Example uses `name` and `url` of a PDF. |
| Page | A Web Page. Extends Document ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-page)). | Inherits Document. Example uses `name` and `url`. |
| Image | An image document of any kind. Extends Document ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-image)). | Inherits Document. Example uses `name` and `url` Links with `mediaType`. |
| Video | A video document of any kind. Extends Document ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-video)). | Inherits Document. Example uses `name`, `url`, `duration`. |
| Audio | An audio document of any kind. Extends Document ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-audio)). | Inherits Document. Example uses `name` and a `url` Link with `mediaType`. |
| Event | Any kind of event ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-event)). | Inherits Object. Example uses `name`, `startTime`, `endTime`. |
| Place | A logical or physical location ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-place)). | `accuracy`, `altitude`, `latitude`, `longitude`, `radius`, `units`, plus Object properties. |
| Profile | A content object that describes another Object, typically an Actor. Uses `describes` ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-profile)). | `describes`, plus Object properties. |
| Relationship | A relationship between two individuals. Uses `subject`, `object`, `relationship` ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-relationship)). | Those three properties, plus Object properties. |
| Tombstone | A content object that has been deleted. Uses `formerType` and `deleted` ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-tombstone)). | `formerType`, `deleted`, plus Object properties. |
| Collection / OrderedCollection | Ordered or unordered sets of Object or Link instances ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-collection)). | `totalItems`, `items` / `orderedItems`, paging properties. |
| Mention | A specialized Link that represents an @mention ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-mention)). | Link properties. Used as a tag, not as a stored document. |
| Hashtag | Metadata tag for casual categorization. Not in the 2017 Vocabulary REC; documented in [Miscellany](https://swicg.github.io/miscellany/). | `name`, optional `href`. Used as a tag. |

Property notes used in the mappings ([AS2V §4](https://www.w3.org/TR/activitystreams-vocabulary/#properties)):

- `name`: human-readable plain-text name. HTML markup MUST NOT be included.
- `summary`: natural language summarization encoded as HTML.
- `content`: textual representation. By default HTML. `mediaType` may indicate a different type.
- `url`: identifies one or more links to representations of the object.
- `attachment`: resource attached or related, similar to email attachments.
- `image` / `icon`: Image or Link describing the object.
- `duration`: `xsd:duration` for a time-bound resource.
- `location`: physical or logical locations.
- `startTime` / `endTime`: actual or expected start and end.
- `inReplyTo`: entities for which this object is a response.
- `attributedTo`: entities to which the object is attributed.
- `published` / `updated`: `xsd:dateTime`.
- `tag`: associated objects; association by reference, unlike `attachment`.
- `generator`: entity that generated the object.
- `preview`: entity that provides a preview.
- ActivityPub `source`: source from which `content` markup was derived, for provenance or later editing ([AP §3.3](https://www.w3.org/TR/2018/REC-activitypub-20180123/#the-source-property)).

[AS2C §4.1.1](https://www.w3.org/TR/activitystreams-core/#text-representations) **[spec]**: `name` SHOULD be derived from creator input. `summary` SHOULD be used as a fallback text representation.

Question is an Activity type, not an Object content type ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-question)). Actor types (Person, Application, Group, Organization, Service) are actors, not content documents. Presence Person, Blog, Organization, and Application are actors in the glossary.

## 5. Mapping analysis

Each mapping below is **[proposal]**. XML skeletons are minimal DocBook 5 and are not Presence storage decisions. “Root” means the 5.2 RELAX NG `start` pattern allows the element as a document element. A root still needs `version` to satisfy Schematron.

Natural property correspondences that recur:

| ActivityStreams | DocBook candidate | Fit |
| --- | --- | --- |
| `name` | `title` | Strong. Both are human-readable names. AS `name` MUST NOT include HTML. |
| `content` | `para`, `simpara`, `section` | Workable. AS default `content` is HTML; DocBook body is DocBook markup. |
| `summary` | `abstract` in `info` | Workable. AS `summary` is HTML; DocBook `abstract` is block DocBook. |
| `attributedTo` | `author` / `authorgroup` | Workable. DocBook `author` is bibliographic credit, not necessarily an ActivityPub actor IRI. |
| `published` | `pubdate` or `date` | Workable. `pubdate` accepts dateTime. |
| `updated` | `revhistory` / `revision` / `date` | Poor to workable. No single updated timestamp element. |
| `image` / `icon` / `attachment` | `mediaobject`, `cover`, `figure` | Workable for media files. Weak for attached ActivityStreams objects. |
| `url` | `imagedata/@fileref`, `link`, `bibliosource` | Workable as a pointer. |
| `location` | `address` | Poor to workable. `address` is postal; Place may be coordinates. |
| `startTime` / `endTime` | `date`, `confdates` | Poor. Those elements are publication or conference dates. |
| `inReplyTo` | `bibliorelation`, `link` | Poor. No reply element. |
| `tag` | `keywordset`, `subjectset` | Workable for keyword strings. Weak for Person or Hashtag objects. |
| `id` | `xml:id` or a URI in `info` | Poor. `xml:id` is an NCName, not an ActivityPub IRI. |
| `source` | the DocBook document itself, if DocBook is the source | Workable as provenance of `content`, per AP §3.3. |

### 5.1 Object

**Candidate A — `article`.** Root. Strength: workable as a generic container.

```xml
<article xmlns="http://docbook.org/ns/docbook" version="5.2">
  <title>A Simple, non-specific object</title>
  <para>Optional body.</para>
</article>
```

Maps `name` → `title`, `content` → `para`. Does not express Object identity, audience, or replies. A generic Object has no required body; an `article` requires a title.

**Candidate B — `topic`.** Root. Strength: workable, weaker conventional usage.

```xml
<topic xmlns="http://docbook.org/ns/docbook" version="5.2">
  <title>A Simple, non-specific object</title>
  <para>Optional body.</para>
</topic>
```

`topic` is narrative-neutral ([TDG52 topic](https://tdg.docbook.org/tdg/5.2/topic.html)). That neutrality is closer to a generic Object than `article` is, and farther from publishing practice.

### 5.2 Link

**Candidate A — `link` inside a document.** Child only. Strength: poor as a document.

```xml
<para>See <link xmlns:xlink="http://www.w3.org/1999/xlink"
               xlink:href="http://example.org/abc">An example link</link>.</para>
```

DocBook `link` is an inline hypertext element ([TDG52 link](https://tdg.docbook.org/tdg/5.2/link.html)). An ActivityStreams Link is a qualified reference with `href`, `rel`, and `mediaType` ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-link)). A Link is not a content document.

**Candidate B — `article` whose body is a single `link`.** Root. Strength: poor. It stores a pointer as a document.

### 5.3 Article

Presence Article federates as ActivityPub `Article` (`GLOSSARY.md`).

**Candidate A — `article` with `info`, sections, and paragraphs.** Root. Strength: strong.

```xml
<article xmlns="http://docbook.org/ns/docbook" version="5.2">
  <info>
    <title>What a Crazy Day I Had</title>
    <author><personname>Sally</personname></author>
    <pubdate>2014-12-12T12:12:12Z</pubdate>
    <abstract><para>A day in the life.</para></abstract>
  </info>
  <section>
    <title>Morning</title>
    <para>You will never believe …</para>
  </section>
</article>
```

Maps `name` → `title`, `content` → sections and paragraphs, `summary` → `abstract`, `attributedTo` → `author`, `published` → `pubdate`, `image` → `mediaobject` or `cover`. This is the shape Asciidoctor and Pandoc already emit for standalone documents ([Asciidoctor](https://docs.asciidoctor.org/asciidoctor/latest/docbook-backend/), [Pandoc template](https://raw.githubusercontent.com/jgm/pandoc-templates/master/default.docbook5)). The fedblog seed uses the same root (`fedblog/fixtures/hello.xml`).

Does not map well: ActivityPub `id`, `inReplyTo`, `to`/`cc`, HTML `content` as HTML, `replies` collection. DocBook `article` is a technical-document component; ActivityStreams Article is “any kind of multi-paragraph written work.” The names coincide. The types are not the same specification object.

**Candidate B — `book`.** Root. Strength: poor for a single Article. A book expects chapters ([TDG52 ch. 2](https://tdg.docbook.org/tdg/5.2/ch02.html)).

**Candidate C — `chapter` as root.** Root. Strength: workable, unconventional. A chapter is “a chapter of a book” ([TDG52 chapter](https://tdg.docbook.org/tdg/5.2/chapter.html)).

**Candidate D — `topic`.** Root. Strength: workable for a modular article, weaker publishing convention.

### 5.4 Note

Presence Note federates as a standalone ActivityPub `Note`. Presence Comment is a Note with `inReplyTo` (`GLOSSARY.md`).

**Candidate A — short `article` with one `para` or `simpara`.** Root. Strength: workable.

```xml
<article xmlns="http://docbook.org/ns/docbook" version="5.2">
  <info>
    <title>A Word of Warning</title>
    <author><personname>Sally</personname></author>
    <pubdate>2014-12-12T12:12:12Z</pubdate>
  </info>
  <simpara>Looks like it is going to rain today. Bring an umbrella!</simpara>
</article>
```

AS Note is typically less than a single paragraph ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-note)). An `article` still requires a title. Many Notes in the wild have `content` and no `name`. [AS2C §4.1.1](https://www.w3.org/TR/activitystreams-core/#text-representations) allows `summary` as fallback text. A required DocBook title is a structural mismatch when the Note has no name.

**Candidate B — root `para` or `simpara`.** Root in 5.1/5.2. Strength: workable for the body, poor for metadata.

```xml
<simpara xmlns="http://docbook.org/ns/docbook" version="5.2">
  Looks like it is going to rain today. Bring an umbrella!
</simpara>
```

`para` forbids `title` in `info` ([5.2 `db.para.info`](https://docs.oasis-open.org/docbook/docbook/v5.2/os/rng/docbook.rnc)). Author, publication date, and reply links have no natural place on a root paragraph. Schema-valid is not the same as a conventional document.

**Candidate C — DocBook `note` as root.** Root via `db.admonition.blocks`. Strength: poor. DocBook `note` is an admonition set off from the text ([TDG52 note](https://tdg.docbook.org/tdg/5.2/note.html)). ActivityStreams Note is a short written work.

**Candidate D — `formalpara`.** Root. Strength: workable when the Note has both a name and one paragraph.

```xml
<formalpara xmlns="http://docbook.org/ns/docbook" version="5.2">
  <title>A Word of Warning</title>
  <para>Looks like it is going to rain today.</para>
</formalpara>
```

`inReplyTo` does not map. A Comment is a Note with `inReplyTo`; DocBook has no reply wrapper.

### 5.5 Page

**Candidate A — `article`.** Root. Strength: strong for a stored page body; workable when the Page is only a URL.

```xml
<article xmlns="http://docbook.org/ns/docbook" version="5.2">
  <info>
    <title>Omaha Weather Report</title>
    <bibliosource>http://example.org/weather-in-omaha.html</bibliosource>
  </info>
  <para>Forecast body, if stored.</para>
</article>
```

AS Page is a Web Page and extends Document ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-page)). The Vocabulary example is a name plus URL. A DocBook `article` can hold the page body. [TDG52 bibliosource](https://tdg.docbook.org/tdg/5.2/bibliosource.html) **[guide]**: `bibliosource` is the source of a document, the Dublin Core `source` relation. Using it for an AS Page `url` is a pointer convention, not a spec mapping. If the Page is only a remote URL, the document is a pointer, not the page.

**Candidate B — `topic`.** Root. Strength: workable. Online help topics are described as stand-alone pages in the assembly discussion ([DB51 Appendix B.1.1](https://docs.oasis-open.org/docbook/docbook/v5.1/os/docbook-v5.1-os.html#s.assembly)).

### 5.6 Image

**Candidate A — `article` with `figure` / `mediaobject`.** Root. Strength: strong when the Image is a published object with a name and optional caption.

```xml
<article xmlns="http://docbook.org/ns/docbook" version="5.2">
  <title>Cat Jumping on Wagon</title>
  <figure>
    <title>Cat Jumping on Wagon</title>
    <mediaobject>
      <imageobject>
        <imagedata fileref="http://example.org/image.jpeg"/>
      </imageobject>
    </mediaobject>
  </figure>
</article>
```

Maps `name` → `title`, `url` → `imagedata/@fileref`, `content` → caption or surrounding `para`, `summary` → `abstract`. Multiple AS `url` values with different `mediaType`s map to alternative `imageobject` children; DocBook selects one representation ([TDG52 mediaobject](https://tdg.docbook.org/tdg/5.2/mediaobject.html)).

**Candidate B — root `figure`.** Root. Strength: workable. `figure` requires a title.

**Candidate C — root `mediaobject` or `imageobject`.** Root. Strength: workable for the binary pointer, poor for attribution and prose. `imageobject` is a wrapper for `imagedata` ([TDG52 imageobject](https://tdg.docbook.org/tdg/5.2/imageobject.html)).

Does not map well: `width`/`height` on an Image object versus `imagedata` viewport attributes; ActivityStreams Image as both a Document and an `image`/`icon` property value.

### 5.7 Video

**Candidate A — `article` with `mediaobject` / `videoobject`.** Root. Strength: strong for a titled video document.

```xml
<article xmlns="http://docbook.org/ns/docbook" version="5.2">
  <title>Puppy Plays With Ball</title>
  <mediaobject>
    <videoobject>
      <videodata fileref="http://example.org/video.mkv"/>
    </videoobject>
  </mediaobject>
</article>
```

Maps `name` → `title`, `url` → `videodata/@fileref`, `preview` → second `videoobject` or `imageobject` alternative, `image` → poster `imageobject`. `duration` (`PT2H`) has no DocBook media-duration element. `videodata` points at external video data ([TDG52 videodata](https://tdg.docbook.org/tdg/5.2/videodata.html)).

**Candidate B — root `mediaobject`.** Root. Strength: workable.

### 5.8 Audio

**Candidate A — `article` with `audioobject`.** Root. Strength: strong, same pattern as Video.

```xml
<article xmlns="http://docbook.org/ns/docbook" version="5.2">
  <title>Interview With A Famous Technologist</title>
  <mediaobject>
    <audioobject>
      <audiodata fileref="http://example.org/podcast.mp3"/>
    </audioobject>
  </mediaobject>
</article>
```

`duration` again has no natural DocBook counterpart. `audiodata` points at external audio data ([TDG52 audiodata](https://tdg.docbook.org/tdg/5.2/audiodata.html)).

### 5.9 Document

**Candidate A — `article` with `mediaobject` or a URI.** Root. Strength: workable.

```xml
<article xmlns="http://docbook.org/ns/docbook" version="5.2">
  <info>
    <title>4Q Sales Forecast</title>
    <bibliosource>http://example.org/4q-sales-forecast.pdf</bibliosource>
  </info>
  <para>Optional description.</para>
</article>
```

AS Document is “a document of any kind” ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-document)). The example is a name and a PDF URL. DocBook can describe the document and point at the file. DocBook is itself a document vocabulary; an AS Document whose bytes are already DocBook could be stored as that DocBook document. An AS Document whose bytes are PDF is an attachment, not a DocBook body.

**Candidate B — root `mediaobject` with `textobject`.** Root. Strength: poor to workable. `textobject` is an alternative representation inside a media wrapper, not a general file object.

### 5.10 Event

**Candidate A — `article` with prose dates.** Root. Strength: poor.

```xml
<article xmlns="http://docbook.org/ns/docbook" version="5.2">
  <info>
    <title>Going-Away Party for Jim</title>
    <date>2014-12-31T23:00:00-08:00</date>
  </info>
  <para>Going-away party.</para>
</article>
```

AS Event is any kind of event, with `startTime` and `endTime` ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-event)). DocBook `date` identifies a date and does not distinguish start from end ([TDG52 date](https://tdg.docbook.org/tdg/5.2/date.html)). `confgroup` / `confdates` describe a conference for which a document was written ([TDG52 confgroup](https://tdg.docbook.org/tdg/5.2/confgroup.html)), not an Event object. `location` maps only as well as Place maps.

**Candidate B — `article` with `confgroup`.** Root. Strength: poor. Conference metadata is about the document’s occasion, not a calendar event.

### 5.11 Place

**Candidate A — `article` containing `address`.** Root. Strength: workable for a named postal place; poor for a coordinate place.

```xml
<article xmlns="http://docbook.org/ns/docbook" version="5.2">
  <title>Work</title>
  <address>
    <street>1 Example Street</street>
    <city>Fresno</city>
    <country>USA</country>
  </address>
</article>
```

**Candidate B — root `address`.** Root. Strength: workable for postal structure, poor as a named Place. Root `address` has no title.

AS Place may be only a name, or a name plus latitude, longitude, radius, altitude, accuracy, and units ([AS2V §5.3](https://www.w3.org/TR/activitystreams-vocabulary/#places)). Section 5.3 sits under Implementation Notes and is not marked non-normative. DocBook `address` is a postal address ([TDG52 address](https://tdg.docbook.org/tdg/5.2/address.html)). Coordinates have no DocBook element. `bibliocoverage` is Dublin Core spatial or temporal coverage of a document ([TDG52 bibliocoverage](https://tdg.docbook.org/tdg/5.2/bibliocoverage.html)), not a Place object.

### 5.12 Profile

**Candidate A — `article` with `author` or `person` in the body.** Root. Strength: workable.

```xml
<article xmlns="http://docbook.org/ns/docbook" version="5.2">
  <info>
    <title>Sally's Profile</title>
    <author>
      <personname>Sally Smith</personname>
      <personblurb><para>Short biography.</para></personblurb>
    </author>
  </info>
  <para>Profile body.</para>
</article>
```

AS Profile describes another Object, typically an Actor, via `describes` ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-profile)). DocBook `person` associates a name with address, affiliation, email, blurb, and URI ([TDG52 person](https://tdg.docbook.org/tdg/5.2/person.html)). `person` is not a root. `describes` has no DocBook property. Presence Person is an actor account, not a profile document (`GLOSSARY.md`).

**Candidate B — root `personblurb`.** Root. Strength: poor. A blurb is a short description of a person, not a Profile object.

### 5.13 Relationship

**Candidate A — `article` with `bibliorelation`.** Root. Strength: poor.

```xml
<article xmlns="http://docbook.org/ns/docbook" version="5.2">
  <info>
    <title>Sally is an acquaintance of John</title>
    <bibliorelation>acquaintanceOf</bibliorelation>
  </info>
  <para>Sally is an acquaintance of John.</para>
</article>
```

AS Relationship connects `subject` and `object` with a `relationship` IRI ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-relationship)). DocBook `bibliorelation` is the Dublin Core relation of a document to another resource ([TDG52 bibliorelation](https://tdg.docbook.org/tdg/5.2/bibliorelation.html)). It does not name two people and a relationship type.

### 5.14 Tombstone

**Candidate A — `article` stating deletion.** Root. Strength: poor.

```xml
<article xmlns="http://docbook.org/ns/docbook" version="5.2" status="deleted">
  <info>
    <title>This image has been deleted</title>
    <date>2016-05-03T00:00:00Z</date>
  </info>
  <para>Former type: Image.</para>
</article>
```

AS Tombstone represents a deleted object, with `formerType` and `deleted` ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-tombstone)). DocBook `status` is an editorial or publication status string on some elements ([TDG52 article](https://tdg.docbook.org/tdg/5.2/article.html)). There is no tombstone element, no former-type element, and no deletion timestamp element. `remark` is a draft editorial comment ([TDG52 remark](https://tdg.docbook.org/tdg/5.2/remark.html)), not a deletion record.

### 5.15 Collection and OrderedCollection

Relevant only if a collection were stored as a content document. ActivityPub outboxes and followers are collections, not Presence Articles or Notes.

**Candidate A — `set` or `book`.** Root. Strength: poor. A `set` is a collection of books ([TDG52 set](https://tdg.docbook.org/tdg/5.2/set.html)). An ActivityStreams Collection is a set of Object or Link instances.

**Candidate B — `bibliography` or `toc`.** Root. Strength: poor. Those are navigation components, not social collections.

**Candidate C — `assembly`.** Root of the assembly schema. Strength: poor for ActivityStreams collections. An assembly outlines references to documentation resources ([TDG52 assembly](https://tdg.docbook.org/tdg/5.2/assembly.html)).

### 5.16 Mention and Hashtag

These are tags, not content documents.

**Candidate — `link` or `keyword` inside a document.** Child. Strength: workable as inline markup, not as a stored object.

```xml
<para>Mention of
  <link xmlns:xlink="http://www.w3.org/1999/xlink"
        xlink:href="http://example.org/joe">Joe</link>.</para>
```

Mention is a Link ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-mention)). Hashtag is a metadata tag ([Miscellany](https://swicg.github.io/miscellany/)). DocBook `keywordset` stores freely chosen keywords ([TDG52 keywordset](https://tdg.docbook.org/tdg/5.2/keywordset.html)). Neither Mention nor Hashtag needs its own DocBook document.

## 6. Combinations that look especially useful

All items in this section are **[proposal]**.

- **AS Article → DocBook `article`** with `title`/`info`, optional `abstract`, `author`, `pubdate`, `section`, `para`, and `mediaobject`. This is the combination with the strongest structural and usage support.
- **AS Page → DocBook `article`**, same body model, with a URI in bibliographic metadata when the page also has a web address.
- **AS Note → short DocBook `article`** when a title or metadata wrapper is wanted; **root `simpara`/`para`** only when the document is the paragraph itself and metadata lives outside the XML.
- **AS Image, Video, Audio → DocBook `article` or `figure` containing `mediaobject`**, with `imagedata` / `videodata` / `audiodata` `@fileref` for the AS `url`.
- **AS Document → DocBook `article`** that either contains the document body or points at an external file.
- **AS Profile → DocBook `article`** whose `info` or body carries `person` / `author` metadata.
- **AS Place → DocBook `article` containing `address`**, when the place is postal. Coordinate places need a representation DocBook does not define.
- **Shared metadata pattern:** `info` as the home for `name`→`title`, `summary`→`abstract`, `attributedTo`→`author`, `published`→`pubdate`, `tag`→`keywordset`.

## 7. False friends

- **DocBook `note` and ActivityStreams Note.** DocBook `note` is an admonition ([TDG52 note](https://tdg.docbook.org/tdg/5.2/note.html)). ActivityStreams Note is a short written work ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-note)). Presence Note is that ActivityStreams type (`GLOSSARY.md`). The shared English word is the trap.
- **DocBook `article` and ActivityStreams Article.** DocBook `article` is a general-purpose container for articles, journal articles, white papers, and similar documents ([TDG52 article](https://tdg.docbook.org/tdg/5.2/article.html)). ActivityStreams Article is any multi-paragraph written work ([AS2V](https://www.w3.org/TR/activitystreams-vocabulary/#dfn-article)). The DocBook element is a strong structural candidate. It is not the ActivityStreams type.
- **DocBook `topic`.** A modular documentation unit, usually assembled ([TDG52 topic](https://tdg.docbook.org/tdg/5.2/topic.html), [TDG52 ch. 6](https://tdg.docbook.org/tdg/5.2/ch06.html)). It is not an ActivityStreams type and not a Presence Article.
- **DocBook `simplesect`.** A terminal section with a required title ([TDG52 simplesect](https://tdg.docbook.org/tdg/5.2/simplesect.html)). It can be a root. It is a section, not a Note or a Page.
- **Root `para`.** The 5.1 and 5.2 schemas allow `para` as a document root ([5.2 `start`](https://docs.oasis-open.org/docbook/docbook/v5.2/os/rng/docbook.rnc)). [TDG52 ch. 2](https://tdg.docbook.org/tdg/5.2/ch02.html#roots) also lists `para` among V5.0 roots. A root paragraph is schema-valid. It is still a paragraph: title is forbidden, and it is not an Article or Note document in publishing practice.
- **DocBook `person` and Presence Person / AS Profile.** DocBook `person` is bibliographic metadata and is not a root ([TDG52 person](https://tdg.docbook.org/tdg/5.2/person.html)). Presence Person is an actor account. AS Profile describes an object.
- **DocBook `address` and AS Place.** Postal address versus a logical or physical location that may be coordinates.
- **DocBook `bibliorelation` and AS Relationship.** Document-to-resource relation versus a relationship between two individuals.
- **`confgroup` and AS Event.** Conference metadata for a document versus an event object.
- **`procedure` / `task` / `qandaset`.** Useful DocBook structures with no ActivityStreams content-type counterpart. AS Question is an Activity.

## 8. Gaps

### 8.1 ActivityStreams types with no natural DocBook document shape

- **Link** and **Mention**: qualified references, not documents.
- **Hashtag**: a tag.
- **Relationship**: a triple of subject, relationship, and object.
- **Tombstone**: a deletion marker with `formerType` and `deleted`.
- **Event**: needs `startTime`, `endTime`, and often `location`; DocBook dates are publication or conference metadata.
- **Place** when the place is coordinates, radius, altitude, or a logical location with no postal form.
- **Collection / OrderedCollection**: social or protocol collections, not books or bibliographies.
- **Object** with no `name` and no `content`: DocBook’s titled document roots expect a title.

Properties with no natural DocBook counterpart include ActivityPub `id` as an IRI, `inReplyTo`, `replies`, `to`/`cc`/`bto`/`bcc`, `duration`, `formerType`, `deleted`, `describes`, `subject`/`relationship`, latitude/longitude, and HTML `content` as HTML.

### 8.2 DocBook structures with no ActivityStreams counterpart

- Book hierarchy: `set`, `book`, `part`, `chapter`, `preface`, `appendix`, `colophon`, `dedication`, `acknowledgements`.
- Reference pages: `refentry` and man-page metadata.
- Indexes, glossaries, TOCs, and assemblies.
- Admonitions, callouts, programming synopses, `cmdsynopsis`.
- CALS and HTML tables as publishing structures.
- Revision history, copyright, legalnotice, print history, publisher metadata.
- Effectivity, profiling, and transclusion attributes.

These structures matter if a stored document is a technical publication. They do not correspond to ActivityStreams Object types.

## 9. Open questions

These are research questions. This note does not resolve them.

- If Presence ever stored a rich XML document, would Article, Note, and Comment share one DocBook root, or would Note and Comment use a smaller document?
- Would a Note without `name` receive a generated DocBook `title`, or would the stored document omit a titled root?
- Would ActivityStreams `content` HTML be converted into DocBook blocks, stored beside DocBook, or kept only as the wire representation?
- Would ActivityPub `source` ever carry DocBook, given that `source` is provenance of `content` and not a dump of internal persistence (`presence/docs/representation-and-projection.md`)?
- How would `inReplyTo` be represented if a Comment were stored as DocBook?
- How would Place coordinates, Event times, Relationship triples, and Tombstone fields be stored if those types were later published?
- Would schema-valid roots such as `para`, `note`, `topic`, and `mediaobject` be treated as documents, or only conventional roots such as `article`?
- Would a profile pin DocBook 5.2 OASIS, or a later community 5.2.1 schema?
- How would `xml:id` relate to ActivityPub `id`, given that `xml:id` is an ID and ActivityPub `id` is an IRI?
- fedblog’s open question remains local to fedblog: which ingested objects become DocBook articles versus a note schema.

## 10. Sources

### DocBook specifications and schemas

- https://docs.oasis-open.org/docbook/docbook/v5.1/os/docbook-v5.1-os.html
- https://docs.oasis-open.org/docbook/docbook/v5.1/os/docbook-v5.1-os.pdf
- https://docs.oasis-open.org/docbook/docbook/v5.1/os/docbook-v5.1-os.xml
- https://docs.oasis-open.org/docbook/docbook/v5.1/cs01/docbook-v5.1-cs01.html
- https://docs.oasis-open.org/docbook/docbook/v5.1/os/schemas/
- https://docs.oasis-open.org/docbook/docbook/v5.1/os/schemas/rng/docbook.rnc
- https://docs.oasis-open.org/docbook/docbook/v5.1/os/schemas/sch/docbook.sch
- https://docs.oasis-open.org/docbook/docbook/v5.1/os/schemas/rng/assembly.rnc
- https://docs.oasis-open.org/docbook/docbook/v5.2/
- https://docs.oasis-open.org/docbook/docbook/v5.2/os/
- https://docs.oasis-open.org/docbook/docbook/v5.2/os/docbook-v5.2-os.html
- https://docs.oasis-open.org/docbook/docbook/v5.2/os/docbook-v5.2-os.pdf
- https://docs.oasis-open.org/docbook/docbook/v5.2/os/rng/docbook.rnc
- https://docs.oasis-open.org/docbook/docbook/v5.2/os/sch/docbook.sch
- https://docs.oasis-open.org/docbook/docbook/v5.2/os/rng/assembly.rnc
- https://docs.oasis-open.org/docbook/specs/docbook-5.0-spec-os.html
- https://docs.oasis-open.org/docbook/docbook/v5.1.1/docbook-v5.1.1.html

### DocBook guides and community pages

- https://tdg.docbook.org/tdg/5.2/ and element pages under that tree, including `article`, `book`, `chapter`, `section`, `topic`, `para`, `simpara`, `note`, `mediaobject`, `imageobject`, `videoobject`, `audioobject`, `figure`, `person`, `address`, `info`, `simplesect`, `refentry`, `set`, `part`, `abstract`, `author`, `personblurb`, `blockquote`, `pubdate`, `date`, `bibliorelation`, `bibliocoverage`, `bibliosource`, `confgroup`, `assembly`, and the others named in the task list that returned HTTP 200.
- https://tdg.docbook.org/tdg/5.1/
- https://docbook.org/
- https://docbook.org/docs/
- https://docbook.org/ns/
- https://docbook.org/schemas/
- https://docbook.org/schemas/docbook/
- https://docbook.org/schemas/simplified/
- https://docbook.org/schemas/publishers/

### ActivityStreams and ActivityPub

- https://www.w3.org/TR/activitystreams-vocabulary/
- https://www.w3.org/TR/2017/REC-activitystreams-vocabulary-20170523/
- https://www.w3.org/TR/activitystreams-core/
- https://www.w3.org/TR/2017/REC-activitystreams-core-20170523/
- https://www.w3.org/TR/activitypub/#the-source-property
- https://www.w3.org/TR/2018/REC-activitypub-20180123/
- https://swicg.github.io/miscellany/

### Common usage

- https://www.kernel.org/doc/html/latest/doc-guide/sphinx.html
- https://docs.freebsd.org/en/books/fdp-primer/
- https://docs.freebsd.org/en/books/fdp-primer/structure/
- https://docs.freebsd.org/en/books/fdp-primer/rosetta/
- https://docs.asciidoctor.org/asciidoctor/latest/docbook-backend/
- https://pandoc.org/MANUAL.html
- https://raw.githubusercontent.com/jgm/pandoc/main/src/Text/Pandoc/Writers/DocBook.hs
- https://raw.githubusercontent.com/jgm/pandoc-templates/master/default.docbook5
- https://pagure.io/xmlto
- https://dblatex.sourceforge.net/doc/manual/index.html
- https://wiki.gnome.org/DocumentationProject

### Sources not fetched, or not usable

- https://docs.oasis-open.org/docbook/docbook/v5.1/os/examples/ — HTTP 404.
- https://docs.oasis-open.org/docbook/specs/docbook-5.0 RELAX NG files — 5.0 prose was read; the 5.0 schema files were not fetched. Root and content-model claims for current structure use the 5.1 and 5.2 schemas.
- Community DocBook 5.2.1 at https://cdn.docbook.org/schema/5.2.1/ — named on docbook.org; not fetched.
- https://docs.pagure.org/publican/ and Fedora Publican Users Guide URLs — 404 or Anubis bot challenge.
- https://wiki.gnome.org/DocumentationProject/Mallard — HTTP 403.
- https://tdg.docbook.org/tdg/5.2/ulink.html, `comment.html`, `beginpage.html` — HTTP 404, consistent with 5.0 removals or renames.
- https://tdg.docbook.org/tdg/5.2/meta.html — HTTP 404; `meta.content.html` returned 200.
- https://linux.die.net/man/1/xmlto — HTTP 403.
- https://pandoc.org/chunkedhtml-demo/8.12-docbook.html — HTTP 404.
- https://docs.freebsd.org/en/books/fdp-primer/xml-primer/ — HTTP 404; current primer is AsciiDoc.
- dblatex `/doc/` — HTTP 403; the manual URL above succeeded.
- O’Reilly publisher workflow documentation — not fetched. https://www.oreilly.com/ returned a homepage only.
- KDE documentation — https://docs.kde.org/ fetched; it did not document DocBook roots. https://docs.kde.org/index.html returned 404.
- OASIS 5.2 zip package — directory listing fetched; the zip was not downloaded.

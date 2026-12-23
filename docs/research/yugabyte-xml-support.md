# YugabyteDB YSQL native XML support

YSQL in YugabyteDB v2026.1 stores PostgreSQL `xml` values, checks well-formedness, and runs the PostgreSQL 15 XML function set, including XPath and `XMLTABLE`. Yugabyte marks that surface Early Access. Versions through v2025.2 list `xml` as under development and reject XML operations because the server was built without libxml. XML Schema validation is absent, matching PostgreSQL. Direct indexes on an `xml` column are absent in PostgreSQL and, on the Presence image, fail for lack of an operator class.

This note answers whether Presence Engine can keep substantive application records as XML documents inside relational envelope tables on the current Yugabyte YSQL store. Local Compose runs `yugabytedb/yugabyte:2026.1.3.3-b3` and database `presence`. Architecture direction wants XML as the stored document, with relational envelopes, and leaves existing Plume rows unconverted. Those local facts are context. They are not sources for Yugabyte behaviour.

## Revision read

Fetched on 23 December 2026. Docs HTTP `Date` headers were 23 December 2026. Yugabyte pages carry no `Last-Modified`. `/preview/` redirects to `/stable/`. Stable docs identify the current series as v2026.1 STS. The FAQ names current stable `v2026.1.3.3`.

| Source | Revision / date | Status |
| --- | --- | --- |
| [XML data type and functions [YSQL]](https://docs.yugabyte.com/stable/api/ysql/datatypes/type_xml/) | Stable / v2026.1 STS. Page badge **EARLY ACCESS**. Markdown copy at `.../type_xml/index.md`. | Official YSQL XML reference. |
| [XML support in YSQL](https://docs.yugabyte.com/stable/explore/ysql-language-features/xml-ysql/) | Stable / v2026.1 STS. Explore page has no Early Access badge. | Official tutorial and performance notes. |
| [YSQL data types](https://docs.yugabyte.com/stable/api/ysql/datatypes/) | Stable. `xml` is linked, with no “under development” footnote. | Type inventory. |
| [YSQL data types, v2025.2](https://docs.yugabyte.com/v2025.2/api/ysql/datatypes/), [v2025.1](https://docs.yugabyte.com/v2025.1/api/ysql/datatypes/), [v2024.2](https://docs.yugabyte.com/v2024.2/api/ysql/datatypes/) | Versioned docs. `xml` footnote: “Under development.” `type_xml` URLs return HTTP 404. | Pre-2026.1 inventory. |
| [SQL feature support](https://docs.yugabyte.com/stable/api/ysql/sql-feature-support/) | Stable. XML row has a check mark and a documentation link. | Feature matrix. |
| [SQL feature support, v2025.2](https://docs.yugabyte.com/v2025.2/api/ysql/sql-feature-support/) | XML row has a cross mark and an empty documentation cell. | Pre-2026.1 matrix. |
| [What's new in v2026.1](https://docs.yugabyte.com/stable/releases/ybdb-releases/v2026.1/) | Series notes. XML lands in **v2026.1.0.0**, 29 June 2026, as **[EA]**. Patch **v2026.1.3.3**, 16 December 2026, build `2026.1.3.3-b3`, is “YugabyteDB Anywhere-only… no changes to YugabyteDB.” | Release history. |
| [YugabyteDB releases](https://docs.yugabyte.com/stable/releases/ybdb-releases/) | v2026.1 STS released 29 June 2026. v2025.2 LTS released 11 December 2025. | Series dates. |
| [Release versioning and feature availability](https://docs.yugabyte.com/stable/releases/versioning/#feature-maturity) | Early Access definition. | Maturity vocabulary. |
| [FAQ](https://docs.yugabyte.com/stable/faq/general/) | “The current stable version is v2026.1.3.3.” | Current stable name. |
| [API FAQ](https://docs.yugabyte.com/stable/faq/compatibility/) | YSQL in v2025.1 and later is based on PostgreSQL 15. YCQL described separately. | Compatibility framing. The supported-types list still omits XML. |
| [JSON data types](https://docs.yugabyte.com/stable/api/ysql/datatypes/type_json/), [JSON/JSONB support](https://docs.yugabyte.com/stable/explore/ysql-language-features/jsonb-ysql/) | Stable. | Document-oriented JSON guidance. |
| [Character data types](https://docs.yugabyte.com/stable/api/ysql/datatypes/type_character/), [Binary data types](https://docs.yugabyte.com/stable/api/ysql/datatypes/type_binary/) | Stable. `TEXT` “unlimited length”. `BYTEA` variable-length binary. | Alternative column types. |
| [GIN indexes](https://docs.yugabyte.com/stable/explore/ysql-language-features/indexes-constraints/gin/), [Expression indexes](https://docs.yugabyte.com/stable/explore/ysql-language-features/indexes-constraints/expression-index-ysql/) | Stable. GIN is work in progress. | Index machinery. |
| [ALTER TABLE](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_alter_table/) | PostgreSQL storage parameters “are ignored”. | TOAST-related SQL. |
| [All YB-TServer flags](https://docs.yugabyte.com/stable/reference/configuration/all-flags-yb-tserver/) | `rpc_max_message_size` default `267386880`. | RPC size cap. |
| [Packed rows](https://docs.yugabyte.com/stable/architecture/docdb/packed-rows/), [DocDB data model](https://docs.yugabyte.com/stable/architecture/docdb/data-model/) | Stable. | Storage layout. Silent on XML and TOAST. |
| [YCQL data types](https://docs.yugabyte.com/stable/explore/ycql-language/data-types/), [YCQL JSONB](https://docs.yugabyte.com/stable/api/ycql/type_jsonb/), [YCQL BLOB](https://docs.yugabyte.com/stable/api/ycql/type_blob/), [YCQL Cassandra feature support](https://docs.yugabyte.com/stable/api/ycql/cassandra-feature-support/) | Stable. No XML type. | YCQL inventory. |
| [Voyager PostgreSQL known issues](https://docs.yugabyte.com/stable/yugabyte-voyager/known-issues/postgresql/) | XML type/functions “Fixed In: v2026.1”. Live migration still lists `XML` as unstreamable. | Migration notes. |
| [PostgreSQL 15 §8.13 XML Type](https://www.postgresql.org/docs/15/datatype-xml.html), [§9.15 XML Functions](https://www.postgresql.org/docs/15/functions-xml.html), [§D.3 XML Limits](https://www.postgresql.org/docs/15/xml-limits-conformance.html) | PostgreSQL 15 docs. Site banner on fetch: 19 November 2026. | Used only where Yugabyte points at them. |
| [yugabyte-db issue #1043](https://github.com/yugabyte/yugabyte-db/issues/1043) | Opened 20 March 2019. Closed 24 April 2026. | First-party tracker for libxml / XML type. |
| [Commit 95998cb](https://github.com/yugabyte/yugabyte-db/commit/95998cbc5f2f00f6d4b1684eea88e81917b90804) | 20 February 2026. “[#1043] YSQL: Add XML Support”. Compare: contained in tag `v2026.1.0.0`. | Source change that enabled XML. |
| Tag [`v2026.1.3.3`](https://github.com/yugabyte/yugabyte-db/tree/v2026.1.3.3) | Commit `5106bb324548a81ee3df3bbc939a70bc20e77e88`. Files: `python/yugabyte/build_postgres.py` (`--with-libxml`), `src/postgres/src/include/catalog/pg_type.dat` (`xml`, `typstorage => 'x'`), `src/postgres/src/backend/utils/adt/xml.c` (`xmlvalidate` raises “not implemented”). | Source of the Presence series. |
| Tag [`v2025.2.6.0`](https://github.com/yugabyte/yugabyte-db/tree/v2025.2.6.0) `python/yugabyte/build_postgres.py` | No `libxml` string. `xml.c` still present in the PostgreSQL tree. | Pre-enablement build. |
| Local YSQL on Compose image `yugabytedb/yugabyte:2026.1.3.3-b3`, database `presence` | `SELECT version()` returned `PostgreSQL 15.12-YB-2026.1.3.3-b0`. `pg_config --configure` includes `--with-libxml`. Probes used temporary objects and dropped them. | First-party API of the running Presence image. Observations, not docs. |

PostgreSQL TOAST and large-object chapters were fetched and then left unused as behaviour claims. Yugabyte does not say YSQL inherits PostgreSQL TOAST. Live `lo_create` failed. Those PostgreSQL pages do not own Yugabyte storage facts.

## Short answer

1. **Type.** Current stable YSQL supports the PostgreSQL `xml` type from **v2026.1.0.0** (29 June 2026). Presence’s 2026.1 series includes it. v2024.2, v2025.1, and v2025.2 document `xml` as under development.
2. **Maturity.** The YSQL XML reference is **Early Access**. The 2026.1 notes list the XML data type under EA “Enhanced DDL completeness”, enabled by default. EA is supported, intended to stay backwards compatible, and recommended for product-team validation before production use.
3. **Functions.** Docs claim the PostgreSQL XML implementation: construction, parse/serialize, XPath, `XMLTABLE`, well-formedness, `IS DOCUMENT`, `xmlagg`, and table-to-XML mapping. Yugabyte points at PostgreSQL 15 for the full reference. Queries are XPath 1.0, as in PostgreSQL.
4. **Validation and indexes.** Well-formedness is checked. DTD and XML Schema validation are absent in PostgreSQL 15, and Yugabyte’s `xmlvalidate` is unimplemented. PostgreSQL has no comparison operators and no direct index on `xml`. Yugabyte’s XML page suggests functional indexes. Official docs do not describe a Yugabyte XML operator class.
5. **Other document types.** `json`/`jsonb` are the documented document types, with JSONB preferred for processing and indexing. `text` and `bytea` store opaque payloads. Yugabyte’s JSON pages say JSON may also be stored as `text`, with weaker checking.
6. **Size.** Docs call `TEXT` unlimited and give no XML-specific row cap. RPC messages default to 267386880 bytes. PostgreSQL storage parameters, including TOAST settings, are ignored on YB tables. Large-object docs were not found.
7. **YCQL.** No XML type. YCQL documents JSONB, TEXT, and BLOB.
8. **Presence.** On 2026.1, Presence can store XML as a first-class YSQL `xml` column today. That column is Early Access. Envelope keys stay ordinary relational columns. Application-side Schema validation remains necessary. `text` or `bytea` stay available if Early Access is unacceptable. Existing Plume rows need not move for this finding.

## 1. Does YSQL support the PostgreSQL `xml` type?

### 1.1 Current stable (v2026.1)

The stable YSQL data-type table lists [`xml`](https://docs.yugabyte.com/stable/api/ysql/datatypes/type_xml/) as “XML data”, with a documentation link and no “under development” footnote. [Data types](https://docs.yugabyte.com/stable/api/ysql/datatypes/)

The XML reference says the type “stores Extensible Markup Language (XML) documents” and that “YSQL fully supports the PostgreSQL XML implementation”, including the type, construction functions, XPath, predicates, `XMLTABLE`, and table-to-XML mapping. It points to [PostgreSQL XML functions](https://www.postgresql.org/docs/15/functions-xml.html). [XML data type and functions](https://docs.yugabyte.com/stable/api/ysql/datatypes/type_xml/)

The explore page says YSQL “supports the full range of XML functionality from PostgreSQL” and that XML functionality “is nearly identical” to [PostgreSQL XML](https://www.postgresql.org/docs/15/datatype-xml.html). [XML support in YSQL](https://docs.yugabyte.com/stable/explore/ysql-language-features/xml-ysql/)

SQL feature support marks `XML` with a check and links the XML reference. [SQL feature support](https://docs.yugabyte.com/stable/api/ysql/sql-feature-support/)

v2026.1.0.0 (29 June 2026) lists “[EA] Enhanced DDL completeness”, including “the XML data type”, “Enabled by default”. The same notes’ changelog says “Enables XML data type and associated functions in YSQL” and cites [#1043](https://github.com/yugabyte/yugabyte-db/issues/1043). [v2026.1 release notes](https://docs.yugabyte.com/stable/releases/ybdb-releases/v2026.1/)

Issue #1043, opened 20 March 2019, said XML was unsupported because libxml was missing. It closed on 24 April 2026. [Issue #1043](https://github.com/yugabyte/yugabyte-db/issues/1043)

Commit `95998cb` (20 February 2026) “enables the PG xml data type and all associated XML functions in YSQL by linking the libxml2 library” and adds `--with-libxml` to the PostgreSQL configure step. GitHub compare `v2026.1.0.0...95998cb` reports the commit as behind the tag (`ahead_by` 0, `behind_by` 660), so the change is in v2026.1.0.0. [Commit 95998cb](https://github.com/yugabyte/yugabyte-db/commit/95998cbc5f2f00f6d4b1684eea88e81917b90804)

At tag `v2026.1.3.3`, `python/yugabyte/build_postgres.py` passes `--with-libxml`. `pg_type.dat` defines `xml` with `typstorage => 'x'`. [build_postgres.py](https://github.com/yugabyte/yugabyte-db/blob/v2026.1.3.3/python/yugabyte/build_postgres.py), [pg_type.dat](https://github.com/yugabyte/yugabyte-db/blob/v2026.1.3.3/src/postgres/src/include/catalog/pg_type.dat)

The Presence Compose image’s `pg_config --configure` includes `--with-libxml`. `SELECT version()` on that container returned `PostgreSQL 15.12-YB-2026.1.3.3-b0`. The release notes say v2026.1.3.3 build `2026.1.3.3-b3` is Anywhere-only and changes no YugabyteDB bits. [v2026.1.3.3 notes](https://docs.yugabyte.com/stable/releases/ybdb-releases/v2026.1/#v2026.1.3.3---december-16-2026)

### 1.2 Earlier versions

v2025.2, v2025.1, and v2024.2 data-type tables list `` `xml` `` with footnote “Under development.” The type name is not linked. [v2025.2 data types](https://docs.yugabyte.com/v2025.2/api/ysql/datatypes/), [v2025.1](https://docs.yugabyte.com/v2025.1/api/ysql/datatypes/), [v2024.2](https://docs.yugabyte.com/v2024.2/api/ysql/datatypes/)

v2025.2 SQL feature support marks XML with a cross and no documentation link. [v2025.2 SQL feature support](https://docs.yugabyte.com/v2025.2/api/ysql/sql-feature-support/)

`/v2025.2/api/ysql/datatypes/type_xml/`, and the same path on v2025.1 and v2024.2, returned HTTP 404 on the fetch date. `/v2026.1/` as a docs prefix also returned 404. Stable is the v2026.1 tree.

Voyager’s PostgreSQL known-issues page still describes the old failure: XML functions and the XML data type unsupported, `ERROR: unsupported XML feature`, “This functionality requires the server to be built with libxml support.” Both the functions item and the ingestion item say **Fixed In: v2026.1**. [Voyager PostgreSQL known issues](https://docs.yugabyte.com/stable/yugabyte-voyager/known-issues/postgresql/)

v2025.2.6.0 `build_postgres.py` contains no `libxml` string. PostgreSQL `xml.c` is still in that tree; without `USE_LIBXML` the type’s operations fail. [v2025.2.6.0 build_postgres.py](https://github.com/yugabyte/yugabyte-db/blob/v2025.2.6.0/python/yugabyte/build_postgres.py)

### 1.3 Maturity and documented limitations versus PostgreSQL

The XML reference page is badged **EARLY ACCESS** and links [feature maturity](https://docs.yugabyte.com/stable/releases/versioning/#feature-maturity). [XML data type and functions](https://docs.yugabyte.com/stable/api/ysql/datatypes/type_xml/)

Early Access means: supported by Yugabyte Support; code “well tested”; “Typically these features are not enabled by default”; “Enabling the feature is considered safe”; “Support for the overall feature will not be dropped, though details may change in a subsequent GA release”; “For production use cases, it is recommended to validate the use case with the Yugabyte Product team.” EA documentation “is marked as such.” [Feature maturity](https://docs.yugabyte.com/stable/releases/versioning/#feature-maturity)

The 2026.1 notes mark XML EA and also say “Enabled by default.” That matches the live image: `xml` works with no extra flag. [v2026.1 notes](https://docs.yugabyte.com/stable/releases/ybdb-releases/v2026.1/)

The explore XML page is **not** badged Early Access. The type reference is. [XML support in YSQL](https://docs.yugabyte.com/stable/explore/ysql-language-features/xml-ysql/)

Yugabyte’s XML pages do not list Yugabyte-only XML gaps. They defer to PostgreSQL 15. Those PostgreSQL pages own the inherited limits in §2.

The API FAQ’s “currently supported features” list still names JSONB and omits XML. That page was not updated to match the 2026.1 XML docs. [API FAQ](https://docs.yugabyte.com/stable/faq/compatibility/)

Voyager live migration still lists `XML` among types whose changes “can't be streamed”. That is a Voyager CDC limit after the type itself was fixed. [Voyager known issues](https://docs.yugabyte.com/stable/yugabyte-voyager/known-issues/postgresql/)

## 2. Functions, XPath, XMLTABLE, indexes, Schema validation

### 2.1 What Yugabyte documents as supported

The XML reference lists these as supported. [XML data type and functions](https://docs.yugabyte.com/stable/api/ysql/datatypes/type_xml/)

| Area | Documented surface |
| --- | --- |
| Construction | `xmlcomment`, `xmlconcat`, `xmlelement`, `xmlattributes`, `xmlforest`, `xmlpi`, `xmlroot` |
| Parse / serialize | `xmlparse`, `xmlserialize` |
| XPath | `xpath`, `xpath_exists`, `xmlexists`, `XMLTABLE` |
| Aggregation | `xmlagg` |
| Well-formedness | `xml_is_well_formed`, `xml_is_well_formed_document`, `xml_is_well_formed_content` |
| Predicates | `IS DOCUMENT`, `IS NOT DOCUMENT` |
| Mapping | `table_to_xml`, `query_to_xml`, `cursor_to_xml`, `schema_to_xml`, and the `*schema*` companions |

The explore page shows `CREATE TABLE … data xml`, inserts, `xpath`, `xpath_exists`, `XMLTABLE`, `table_to_xml`, `query_to_xml`, `xmlagg`, `xmlparse`, `xmlserialize`, and namespaced XPath. [XML support in YSQL](https://docs.yugabyte.com/stable/explore/ysql-language-features/xml-ysql/)

Commit `95998cb` lists the same families, plus `xmlbinary` (`base64`/`hex`) and `XMLTABLE` clauses including `FOR ORDINALITY`, `XMLNAMESPACES`, and `LATERAL`. [Commit 95998cb](https://github.com/yugabyte/yugabyte-db/commit/95998cbc5f2f00f6d4b1684eea88e81917b90804)

Yugabyte tells readers to use PostgreSQL 15 for “the full reference and detailed descriptions of all XML functions.” [XML data type and functions](https://docs.yugabyte.com/stable/api/ysql/datatypes/type_xml/)

### 2.2 Inherited PostgreSQL 15 limits

PostgreSQL 15 §8.13: the `xml` type checks well-formedness. It stores well-formed documents and content fragments. Use requires `configure --with-libxml`. “The xml type does not validate input values against a document type declaration (DTD)… There is also currently no built-in support for validating against other XML schema languages such as XML Schema.” [PostgreSQL 15 §8.13](https://www.postgresql.org/docs/15/datatype-xml.html)

The same section: `xml` “does not provide any comparison operators.” “Since there are no comparison operators for the xml data type, it is not possible to create an index directly on a column of this type.” Workarounds named there: cast to a character string and index that, or index an XPath expression. XML values “should therefore typically be accompanied by a separate key field such as an ID.” [PostgreSQL 15 §8.13](https://www.postgresql.org/docs/15/datatype-xml.html)

PostgreSQL 15 §9.15: most XML functions require `--with-libxml`. `xpath` and `xpath_exists` evaluate XPath 1.0. `XMLTABLE` is a `FROM`-clause construct. Mapping functions such as `table_to_xmlschema` emit XML Schema documents that describe a relational mapping; they do not validate instance documents against a user Schema. [PostgreSQL 15 §9.15](https://www.postgresql.org/docs/15/functions-xml.html)

PostgreSQL 15 §D.3: the implementation follows SQL/XML 2003 with some later borrowing. There is one `xml` type. Queries are restricted to XPath 1.0 because libxml2 provides only XPath 1.0. An XPath context item must be a well-formed document. [PostgreSQL 15 §D.3](https://www.postgresql.org/docs/15/xml-limits-conformance.html)

Yugabyte source at `v2026.1.3.3` keeps PostgreSQL’s `xmlvalidate`: it raises `xmlvalidate is not implemented`, with a comment that the function was removed as a security hole involving DTD fetches. [xml.c](https://github.com/yugabyte/yugabyte-db/blob/v2026.1.3.3/src/postgres/src/backend/utils/adt/xml.c)

**Status against the question:**

| Capability | Status |
| --- | --- |
| XML functions | Supported, documented, Early Access |
| XPath | Supported, XPath 1.0, inherited from PostgreSQL 15 |
| XMLTABLE | Supported, documented with an example |
| XML indexes | Direct index on `xml`: absent in PostgreSQL 15. Functional indexes: suggested by Yugabyte, not specified. See §2.3 |
| XML Schema validation | Absent. Same as PostgreSQL 15. `xmlvalidate` unimplemented |

### 2.3 Indexes: docs versus the Presence image

Yugabyte’s XML explore page: “For frequent XPath queries on the same column, consider using functional indexes.” It also says to store frequently queried subvalues as separate columns beside the XML document, and to use `XMLTABLE` to project XML into relational form. [XML support in YSQL](https://docs.yugabyte.com/stable/explore/ysql-language-features/xml-ysql/)

Stable data types footnote 1 lists types that “cannot be part of an `INDEX` `KEY`”. `xml` is not in that list. `json` and `jsonb` are. [Data types](https://docs.yugabyte.com/stable/api/ysql/datatypes/)

Expression indexes are documented in general. [Expression indexes](https://docs.yugabyte.com/stable/explore/ysql-language-features/indexes-constraints/expression-index-ysql/)

GIN / `ybgin` is documented for arrays, JSONB, and `tsvector`, and is “work in progress”. XML is not named. [GIN indexes](https://docs.yugabyte.com/stable/explore/ysql-language-features/indexes-constraints/gin/)

Official docs do not show a worked XML functional index, and they do not document an XML operator class.

Observed on the Presence image, 23 December 2026, then dropped:

- `CREATE TABLE … data xml` and insert of a well-formed document succeeded.
- `'<not-closed>'::xml` failed with `invalid XML content`.
- `xpath`, `xpath_exists`, and `XMLTABLE` succeeded on small documents.
- `xmlvalidate(xml, text)` failed: `xmlvalidate is not implemented`.
- `CREATE INDEX … (data)` on an `xml` column failed: `data type xml has no default operator class for access method "lsm"`.
- `CREATE INDEX … USING ybgin (data)` failed: no default operator class for `ybgin`.
- `CREATE INDEX … ((xpath('/article/title/text()', data)))` failed: `INDEX on column of type 'XMLARRAY' not yet supported`.
- `CREATE INDEX … ((CAST(xpath(...) AS text)))` failed: `functions in index expression must be marked IMMUTABLE`. Catalog `xpath` rows were `provolatile = i`.
- `PRIMARY KEY` of type `XML` failed: `PRIMARY KEY containing column of type 'XML' not yet supported`.

Those index and primary-key results are live observations. They are not in the XML docs.

## 3. Alternative document types and documented modeling guidance

### 3.1 `json` / `jsonb`

YSQL supports `json` and `jsonb`. Both reject documents that do not conform to RFC 7159. `json` stores the input text. `jsonb` stores a decomposed binary form. [JSON data types](https://docs.yugabyte.com/stable/api/ysql/datatypes/type_json/)

The same page records the document-in-a-row pattern: “it has become common to store JSON as the persistent representation of record in a table with just a primary key column and a `json` or `jsonb` column”. [JSON data types](https://docs.yugabyte.com/stable/api/ysql/datatypes/type_json/)

JSON explore docs: JSON “can also be stored as `text`”, but JSON types enforce validity and add operators. “JSONB also supports indexing.” “In general, most applications should prefer to store JSON data as JSONB”, unless key order or exact text must be kept. The worked example is `CREATE TABLE books(k int primary key, doc jsonb not null)`. [JSON/JSONB support](https://docs.yugabyte.com/stable/explore/ysql-language-features/jsonb-ysql/)

JSONB indexes in that guide are expression, partial, and unique indexes on extracted attributes, for example `((doc->>'year')::int)`. [JSON/JSONB support](https://docs.yugabyte.com/stable/explore/ysql-language-features/jsonb-ysql/)

Yugabyte’s FAQ says the product supports “relational (SQL) and semi-structured (JSON) data models”. [FAQ](https://docs.yugabyte.com/stable/faq/general/)

The DocumentDB extension is a separate BSON / MongoDB-wire path, Tech Preview, “not recommended for use in production”, and “not included in released builds”. [DocumentDB extension](https://docs.yugabyte.com/stable/additional-features/pg-extensions/extension-documentdb/)

Yugabyte publishes no XML analogue of the JSON document-table guide beyond the XML tutorial table `employees(id int primary key, data xml)`.

### 3.2 `text` and `bytea`

`TEXT` is “Character string of variable and unlimited length”. Character types may be part of a primary key. [Character data types](https://docs.yugabyte.com/stable/api/ysql/datatypes/type_character/)

`BYTEA` is a “Variable length binary string” and “binary data”. [Binary data types](https://docs.yugabyte.com/stable/api/ysql/datatypes/type_binary/), [Data types](https://docs.yugabyte.com/stable/api/ysql/datatypes/)

PostgreSQL 15, which Yugabyte cites for XML, says the advantage of `xml` over a text field is well-formedness checking plus type-safe XML functions. [PostgreSQL 15 §8.13](https://www.postgresql.org/docs/15/datatype-xml.html)

Voyager’s pre-fix workaround was to convert XML to JSON or to `text` and handle XML in the application. Those items are marked fixed in v2026.1. [Voyager known issues](https://docs.yugabyte.com/stable/yugabyte-voyager/known-issues/postgresql/)

Yugabyte does not tell applications to store XML as `text` or `bytea` on v2026.1.

## 4. TOAST, large objects, and row size

Yugabyte character docs call `TEXT` unlimited. They give no byte cap. [Character data types](https://docs.yugabyte.com/stable/api/ysql/datatypes/type_character/)

Yugabyte binary docs give no `BYTEA` cap. [Binary data types](https://docs.yugabyte.com/stable/api/ysql/datatypes/type_binary/)

The XML pages give no document-size cap. They say XML parsing and XPath “can be CPU-intensive for large documents.” [XML support in YSQL](https://docs.yugabyte.com/stable/explore/ysql-language-features/xml-ysql/)

Stable docs sitemap search for `toast` and `large-object` returned no pages. No YSQL large-object chapter was found.

`ALTER TABLE` docs: PostgreSQL storage parameters “are ignored and only present for compatibility with PostgreSQL.” [ALTER TABLE](https://docs.yugabyte.com/stable/api/ysql/the-sql-language/statements/ddl_alter_table/)

v2026.1.0.0 notes: `ALTER TABLE ALTER COLUMN SET STORAGE` no longer errors and “logs a warning for YB tables.” [v2026.1 notes](https://docs.yugabyte.com/stable/releases/ybdb-releases/v2026.1/)

Flag `ysql_yb_toast_catcache_threshold` is “Size threshold in bytes for a catcache tuple to be compressed.” That is catalog-cache compression, not a documented user-row TOAST mechanism. [All YB-TServer flags](https://docs.yugabyte.com/stable/reference/configuration/all-flags-yb-tserver/)

`rpc_max_message_size`: “The maximum size of a message of any RPC that the server will accept.” Default `267386880`. Restart required. [All YB-TServer flags](https://docs.yugabyte.com/stable/reference/configuration/all-flags-yb-tserver/)

`max_buffer_size_to_rpc_limit_ratio` default `0.9`: “the max buffer size is set to max_buffer_size_to_rpc_limit_ratio*FLAGS_rpc_max_message_size.” [All YB-TServer flags](https://docs.yugabyte.com/stable/reference/configuration/all-flags-yb-tserver/)

Packed rows store a YSQL row as one DocDB key-value pair. The packed-rows page does not discuss large values or TOAST. [Packed rows](https://docs.yugabyte.com/stable/architecture/docdb/packed-rows/)

DocDB is described as a document-oriented key-value store. That “document” is the encoded row, not an XML document type. [DocDB data model](https://docs.yugabyte.com/stable/architecture/docdb/data-model/)

PostgreSQL `pg_type.dat` at the Yugabyte tag sets `xml`, like `text` and `json`, to `typstorage => 'x'`. That is the PostgreSQL catalog default. Yugabyte docs do not say DocDB implements PostgreSQL TOAST from that field. [pg_type.dat](https://github.com/yugabyte/yugabyte-db/blob/v2026.1.3.3/src/postgres/src/include/catalog/pg_type.dat)

Observed on the Presence image:

- `pg_type.typstorage` is `x` for `xml`, `json`, `jsonb`, `text`, and `bytea`.
- `SHOW default_toast_compression` returned `lz4`. `SHOW xmloption` returned `content`. `SHOW xmlbinary` returned `base64`.
- `ALTER TABLE … ALTER COLUMN data SET STORAGE EXTERNAL` on a YB table produced `NOTICE: ALTER action ALTER COLUMN ... SET STORAGE has no effect on YB tables`.
- `SELECT lo_create(0)` failed: `Transaction for catalog table write operation 'pg_largeobject_metadata' not found`. `\lo_list` was empty.
- Insert of an `xml` value built from 2000 `<p>hello world</p>` elements succeeded. `pg_column_size(data)` was 36023. That is one data point, not a documented maximum.

Article-sized XML (tens to a few hundred kilobytes) sits far below the documented RPC default. Official docs do not state a YSQL maximum for `xml`, `text`, or `bytea`.

## 5. YCQL and XML

YCQL data types list strings, numbers, dates, UUIDs, collections, and point to JSONB. XML is absent. [YCQL data types](https://docs.yugabyte.com/stable/explore/ycql-language/data-types/)

YCQL Cassandra feature support lists JSON as JSONB. XML is absent. [Cassandra feature support](https://docs.yugabyte.com/stable/api/ycql/cassandra-feature-support/)

YCQL JSONB “make[s] it easy to model JSON data” and is compared to PostgreSQL JSONB. JSONB columns cannot be part of the primary key. [YCQL JSONB](https://docs.yugabyte.com/stable/api/ycql/type_jsonb/)

YCQL `BLOB` is “arbitrary binary data of variable length.” [YCQL BLOB](https://docs.yugabyte.com/stable/api/ycql/type_blob/)

YCQL `TEXT` / `VARCHAR` are Unicode strings of unlimited length. [YCQL data types](https://docs.yugabyte.com/stable/explore/ycql-language/data-types/)

The API FAQ: YSQL and YCQL are isolated. Data written by one API cannot be queried by the other. Presence uses YSQL. [API FAQ](https://docs.yugabyte.com/stable/faq/compatibility/)

Observed: `CREATE TABLE … data xml` in YCQL failed with `syntax error, unexpected XML_P`.

YCQL has no XML story. Opaque XML bytes could sit in `BLOB` or `TEXT` with no XML type checking. That path is irrelevant to Presence’s YSQL store.

## 6. Practical implication for Presence Engine

Presence already runs Yugabyte YSQL on the 2026.1 series. On that series, `xml` is a real column type: well-formedness is enforced, XPath and `XMLTABLE` run, and the type is enabled by default. A relational envelope (`id`, actor, timestamps, visibility, and other keys) plus an `xml` payload column matches both the Yugabyte XML tutorial shape and PostgreSQL 15’s advice that XML values sit beside a separate key.

That column is Early Access. Yugabyte’s EA rule asks production users to validate the use case with the product team. Details may still change at GA. The overall feature is not supposed to be dropped.

What native XML does **not** give Presence:

- XML Schema or DTD validation. Validate in the application, as with PostgreSQL.
- A primary key of type `xml`. Observed unsupported.
- A direct index on the `xml` column. PostgreSQL documents this; the Presence image rejected the index.
- Documented, proven functional indexes on XPath results. Docs suggest them. Live probes of the obvious forms failed.
- Large-object storage. Undocumented; `lo_create` failed on the image.

JSONB remains the mature documented document type, with indexing guidance. It is the wrong type for XML records that must keep markup, namespaces, and well-formed XML identity.

`text` or `bytea` can hold the same octets on every Yugabyte version Presence might have used, including pre-2026.1. On 2026.1 they give up well-formedness checks and XML functions. They remain the fallback if Early Access is refused.

**Answer to the storage question:** Presence can store XML as a first-class YSQL `xml` column today on the Compose 2026.1 image. XML does not have to live as `text`/`bytea` until native XML exists. Native XML exists, as Early Access, with PostgreSQL’s validation and indexing limits, plus Yugabyte primary-key and index restrictions observed on this image. Envelope tables stay relational. Existing Plume rows can stay as they are until a separate conversion decision.

Diesel 1.4 mapping of `xml` is a Presence client question. It is outside Yugabyte’s sources and was not researched here.

## Unknowns (primary sources silent)

- A documented maximum size for a YSQL `xml`, `text`, or `bytea` value, or for a whole row.
- Whether DocDB implements anything equivalent to PostgreSQL TOAST for user columns.
- Official Yugabyte support for any XML index form, including the functional-index advice on the explore page.
- A GA date or GA criteria for YSQL XML.
- Official large-object support or non-support. No docs page was found.
- Whether later 2026.1 patches changed XML behaviour. Release notes after v2026.1.0.0 do not mention XML except libxml2 static linking in v2026.1.0.0.
- Diesel 1.4 / Rust client support for `xml` on YSQL.

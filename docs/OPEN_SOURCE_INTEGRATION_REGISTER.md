# Open-source integration register

This register applies the 29 December 2026 author policy: audit existing WIDE
capabilities first, then prefer maintained open-source libraries, documented
local interfaces or B67 adapters where they reduce total integration and
maintenance effort without changing approved workflows. Statuses are evidence
states, not product completion claims.

| Requirement | WIDE baseline | Candidate / decision | Integration path | Remaining work / licence |
|---|---|---|---|---|
| B27 English grammar | Harper 3.2.0 already embedded and is WIDE's default provider. **Adopt and extend.** | [Harper](https://github.com/Automattic/harper), Apache-2.0; Rust library, offline English dialects and Weir packs. | Native `harper-core`; new `GrammarProvider` seam and validated byte-based Weirpack API. | Managed pack/profile UI, dictionaries, full-book performance and human quality comparison. Verify redistribution metadata in final packaging. |
| B29 multilingual proofreading | Existing Aspell/Hunspell spell paths and passage language tags; no equivalent grammar provider. **Investigate.** | [LanguageTool](https://github.com/languagetool-org/languagetool), [Hunspell](https://github.com/hunspell/hunspell). | Candidate local service/executable or library adapter; route through B29 and shared provider result contract. | Verify current licences, language assets, memory, process lifecycle, Linux/Windows packaging and offline behavior before choosing. |
| B21–25 narrative/linguistic analysis | Deterministic local reports, readability/pacing and narrative services already exist. **Reuse first; investigate gaps.** | [Textstat](https://github.com/textstat/textstat), [LexicalRichness](https://github.com/lsys/lexicalrichness), [BookNLP](https://github.com/booknlp/booknlp), [spaCy](https://github.com/explosion/spaCy), [Voyant](https://github.com/voyanttools/Voyant), [NLTK](https://github.com/nltk/nltk). | Prefer an optional B67 adapter for heavyweight NLP/model-backed analysis; deterministic core reports remain native. | Audit each retained requirement against actual algorithm and data licences; model downloads, English bias, privacy and install burden are unresolved. |
| B52–57 publication/typesetting | Existing EPUB/DOCX/text compilation and publication profiles must be preserved. **Investigate specific gaps only.** | [Pandoc](https://github.com/jgm/pandoc), [Typst](https://github.com/typst/typst), [Calibre](https://github.com/kovidgoyal/calibre), [EPUBCheck](https://github.com/w3c/epubcheck), [WeasyPrint](https://github.com/Kozea/WeasyPrint). | External executable/library adapter only where it improves a retained output format or validation workflow. | Check output fidelity, licence/data dependencies, Linux/Windows binaries and reproducible packaging before replacement. |
| B24 relationship/timeline visualization | Timeline and relationship data/workspaces are already in WIDE. **No replacement selected.** | [Graphviz](https://graphviz.org/), [Mermaid](https://github.com/mermaid-js/mermaid). | Optional renderer behind existing WIDE views if terminal/export needs justify it. | Current requirement-to-capability comparison remains open; no new dependency without demonstrated benefit. |
| B26/B28 dictionaries and thesaurus | Local spelling dictionaries and offline thesaurus exist. **Reuse WIDE.** | [Hunspell](https://github.com/hunspell/hunspell), [WordNet](https://wordnet.princeton.edu/). | Existing executables/data and current offline thesaurus parser. | Verify dictionary licences/redistribution and narrative vocabulary integration. |
| B35–36 research/reference | WIDE reference and research workspaces exist. **Audit existing workflows first.** | [Zotero](https://github.com/zotero/zotero), [JabRef](https://github.com/JabRef/jabref), [Apache Tika](https://github.com/apache/tika), [Tesseract](https://github.com/tesseract-ocr/tesseract), [Recoll](https://www.recoll.org/). | Interchange or optional B67 adapters; no mandatory external service. | Need scope-specific audit of retained import/search/OCR requirements, licence, subprocess safety and platform packaging. |
| B60/B67 optional authoring integrations | B67 external plugin host and local AI broker exist. **Use this infrastructure.** | [whisper.cpp](https://github.com/ggml-org/whisper.cpp), [Vosk](https://github.com/alphacep/vosk-api), [Piper](https://github.com/OHF-Voice/piper1-gpl), [eSpeak NG](https://github.com/espeak-ng/espeak-ng). | Optional plugins only when an original B01–B67 requirement calls for them. | Dictation/read-back are not added v1.0 requirements here; check model/voice-data licences and plugin permissions if separately authorized. |

## Current focused evaluation

The B27 Harper evidence and known limitations are maintained in
[`B27_HARPER_EVALUATION.md`](B27_HARPER_EVALUATION.md). Future backlog work
should update the relevant row with a time-boxed upstream audit before
implementing the corresponding requirement; a candidate name alone is not a
decision to adopt or a claim that it satisfies the requirement.

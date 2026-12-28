CREATE TABLE IF NOT EXISTS reading_document_original_source(
  document_id TEXT PRIMARY KEY REFERENCES reading_document(id) ON DELETE CASCADE,
  media_type TEXT NOT NULL CHECK(media_type IN(
    'application/vnd.openxmlformats-officedocument.spreadsheetml.sheet',
    'application/vnd.oasis.opendocument.spreadsheet'
  )),
  relative_path TEXT NOT NULL UNIQUE,
  source_sha256 TEXT NOT NULL
);

ALTER TABLE project
  ADD COLUMN word_budget_mode TEXT NOT NULL DEFAULT 'unallocated'
  CHECK(word_budget_mode IN ('unallocated','manual','calculated'));
ALTER TABLE structural_node
  ADD COLUMN word_budget_mode TEXT NOT NULL DEFAULT 'unallocated'
  CHECK(word_budget_mode IN ('unallocated','manual','calculated'));
ALTER TABLE scene
  ADD COLUMN word_budget_mode TEXT NOT NULL DEFAULT 'unallocated'
  CHECK(word_budget_mode IN ('unallocated','manual','calculated'));

UPDATE project SET word_budget_mode = CASE
  WHEN target_words IS NULL THEN 'unallocated' ELSE 'manual' END;
UPDATE structural_node SET word_budget_mode = CASE
  WHEN target_words IS NULL THEN 'unallocated' ELSE 'manual' END;
UPDATE scene SET word_budget_mode = CASE
  WHEN target_words IS NULL THEN 'unallocated' ELSE 'manual' END;

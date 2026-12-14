CREATE TABLE scene_subtree_removal(
  id TEXT PRIMARY KEY,
  root_scene_id TEXT NOT NULL REFERENCES scene(id) ON DELETE RESTRICT,
  created_at TEXT NOT NULL,
  restored_at TEXT
);
CREATE INDEX scene_subtree_removal_root
  ON scene_subtree_removal(root_scene_id, created_at);

CREATE TABLE scene_subtree_removal_member(
  removal_id TEXT NOT NULL REFERENCES scene_subtree_removal(id) ON DELETE RESTRICT,
  member_kind TEXT NOT NULL CHECK(member_kind IN('node','scene')),
  member_id TEXT NOT NULL,
  was_archived INTEGER NOT NULL CHECK(was_archived IN(0,1)),
  previous_status TEXT,
  PRIMARY KEY(removal_id,member_kind,member_id),
  CHECK((member_kind='scene')=(previous_status IS NOT NULL))
);
CREATE TABLE scene_subtree_removal_content_unit(
  removal_id TEXT NOT NULL REFERENCES scene_subtree_removal(id) ON DELETE RESTRICT,
  content_unit_id TEXT NOT NULL REFERENCES content_unit(id) ON DELETE RESTRICT,
  was_archived INTEGER NOT NULL CHECK(was_archived IN(0,1)),
  PRIMARY KEY(removal_id,content_unit_id)
);

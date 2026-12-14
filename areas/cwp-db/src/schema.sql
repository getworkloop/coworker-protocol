-- A binding can exist before its record. Edge endpoints can point at
-- remote objects or other edges. Never recycle a reference or its key.
CREATE TABLE ref_bindings (
    ref_id INTEGER PRIMARY KEY CHECK (ref_id > 0),
    canonical_ref TEXT NOT NULL UNIQUE CHECK (canonical_ref GLOB 'cwp://?*')
);
CREATE TRIGGER stable_ref BEFORE UPDATE ON ref_bindings
BEGIN SELECT RAISE(ABORT, 'immutable reference'); END;
CREATE TRIGGER durable_ref BEFORE DELETE ON ref_bindings
BEGIN SELECT RAISE(ABORT, 'immutable reference'); END;

CREATE TABLE nodes (
    ref_id INTEGER PRIMARY KEY REFERENCES ref_bindings,
    kind TEXT NOT NULL,
    revision INTEGER NOT NULL CHECK(revision > 0),
    props BLOB NOT NULL CHECK(json_valid(props, 8) AND json_type(props) = 'object')
) STRICT;
CREATE INDEX nodes_by_kind ON nodes(kind, ref_id);

CREATE TABLE edges (
    ref_id INTEGER PRIMARY KEY REFERENCES ref_bindings,
    kind TEXT NOT NULL,
    source_id INTEGER NOT NULL REFERENCES ref_bindings,
    target_id INTEGER NOT NULL REFERENCES ref_bindings,
    position INTEGER NOT NULL,
    revision INTEGER NOT NULL CHECK(revision > 0),
    props BLOB NOT NULL CHECK(json_valid(props, 8) AND json_type(props) = 'object'),
    UNIQUE(source_id, kind, target_id)
) STRICT;
CREATE INDEX edges_out ON edges(source_id, kind, position, ref_id);
CREATE INDEX edges_in ON edges(target_id, kind, position, ref_id);

CREATE TRIGGER node_only BEFORE INSERT ON nodes
WHEN EXISTS (SELECT 1 FROM edges WHERE ref_id=NEW.ref_id)
BEGIN SELECT RAISE(ABORT, 'reference belongs to an edge'); END;
CREATE TRIGGER edge_only BEFORE INSERT ON edges
WHEN EXISTS (SELECT 1 FROM nodes WHERE ref_id=NEW.ref_id)
BEGIN SELECT RAISE(ABORT, 'reference belongs to a node'); END;

-- Integers stay private to this database. Consumers see canonical references.
CREATE VIEW node_records AS
SELECT n.ref_id, n.kind,
       json_object('ref', r.canonical_ref, 'kind', n.kind,
                   'revision', n.revision, 'props', json(n.props)) AS record
FROM nodes n JOIN ref_bindings r USING (ref_id);

CREATE VIEW edge_records AS
SELECT e.ref_id, e.kind, e.source_id, e.target_id, e.position,
       json_object('ref', r.canonical_ref, 'kind', e.kind,
                   'source', s.canonical_ref, 'target', t.canonical_ref,
                   'position', e.position, 'revision', e.revision,
                   'props', json(e.props)) AS record
FROM edges e JOIN ref_bindings r USING (ref_id)
JOIN ref_bindings s ON e.source_id=s.ref_id
JOIN ref_bindings t ON e.target_id=t.ref_id;

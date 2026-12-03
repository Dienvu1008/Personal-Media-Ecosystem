-- Catalog schema 1.2 (additive MINOR change, task 25.I). One index for the timeline order:
-- newest capture time first, ties broken by asset id, assets without a capture time last.
-- The timeline query must use exactly this expression to use the index.
CREATE INDEX timeline_order
    ON media_revision (ifnull(captured_at, '') DESC, asset_id DESC)
    WHERE is_original = 1;

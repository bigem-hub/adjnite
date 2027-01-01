// Phase 1: sync repository.
// pull: SELECT from sync_changes WHERE user_id=$1 AND change_id > $cursor ORDER BY change_id LIMIT $n
// push: transaction per batch item; compare base_version; apply upsert/delete; increment version;
// insert sync_changes row; return applied/conflicts.

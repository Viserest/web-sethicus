
import * as s from "drizzle-orm/sqlite-core";

export const dirs = s.sqliteTable(
	"storage_dirs",
	{
		// ids
		id: s.blob("id", { mode: "buffer" })
			.primaryKey()
			.notNull(),
		parent_id: null,

		// details
		name: null,
		symlink: null,
		size: null,

		// timestamps
		...timestamps,
	}
);
export type Directory = typeof dirs.$inferSelect;

export const files = s.sqliteTable(
	"storage_files",
	{
		// ids
		id: s.blob("id", { mode: "buffer" })
			.primaryKey()
			.notNull(),
		dir_id: null,

		// details
		name: null,
		symlink: null,
		size: null,

		// timestamps
		...timestamps,
	}
);
export type File = typeof files.$inferSelect;

export const revisions = s.sqliteTable(
	"storage_revisions",
	{
		// ids
		id: s.blob("id", { mode: "buffer" })
			.primaryKey()
			.notNull(),
		file_id: null,
		version: null,

		// details
		hash: null,
		size: null,

		// timestamps
		...timestamps,
	}
);
export type Revision = typeof revisions.$inferSelect;

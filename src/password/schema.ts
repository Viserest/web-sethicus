
export const passwords = s.sqliteTable(
	"passwords",
	{
		// ids
		id: s.blob("id", { mode: "buffer" })
			.primaryKey()
			.notNull(),

		// details
		namespace: s.text("namespace"),
		username: s.text("username"),
		password: s.text("password"),
		url: s.text("url"),

		// timestamps
	}
);
export type Password = passwords.$inferSelect;

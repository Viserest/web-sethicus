
//
// media
//  movies: id, file_id, library_id, title
//  shows:  id, file_id, library_id, show_id, title
//  music:  id, file_id, library_id, artist_id, album_id, title
//

import { sql } from "drizzle-orm";
import * as s from "drizzle-orm/sqlite-core";

import { users } from "../main/schema";
import { files } from "../storage/schema";

export const libraries = s.sqliteTable(
	"libraries",
	{
		// ids
		id: s.blob("id", { mode: "buffer" })
			.primaryKey()
			.notNull(),

	},
	(t) => [
		s.check("media_movies_id_length", sql`length(${t.id}) = 16`),
	],
);
export type Library = typeof libraries.$inferSelect;

export const movies = s.sqliteTable(
	"media_movies",
	{
		// ids
		id: s.blob("id", { mode: "buffer" })
			.primaryKey()
			.notNull(),
		fileId: s.blob("file_id", { mode: "buffer" })
			.notNull()
			.references(() => files.id, { onDelete: "cascade" }),
		libraryId: s.blob("library_id", { mode: "buffer" })
			.notNull()
			.references(() => libraries.id, { onDelete: "cascade" }),

		// details
		title: s.text("title").notNull(),
	},
	(t) => [
		s.check("media_movies_id_length", sql`length(${t.id}) = 16`),
		s.check("media_movies_file_id_length", sql`length(${t.fileId}) = 16`),
		s.check("media_movies_library_id_length", sql`length(${t.libraryId}) = 16`),
	],
);
export type Movie = typeof movies.$inferSelect;

export const shows = s.sqliteTable(
	"media_shows",
	{
		// ids
		id: s.blob("id", { mode: "buffer" })
			.primaryKey()
			.notNull(),
		coverFileId: s.blob("cover_file_id", { mode: "buffer" })
			.notNull()
			.references(() => files.id, { onDelete: "cascade" }),

		// details
		title: s.text("title").notNull(),
		description: s.text("description").notNull(),
		stars: s.int("stars").notNull(),
	},
	(t) => [
		s.check("media_shows_id_length", sql`length(${t.id}) = 16`),
	],
);
export type Show = typeof shows.$inferSelect;

export const show_items = s.sqliteTable(
	"media_show_items",
	{
		// ids
		id: s.blob("id", { mode: "buffer" })
			.primaryKey()
			.notNull(),
		fileId: s.blob("file_id", { mode: "buffer" })
			.notNull()
			.references(() => files.id, { onDelete: "cascade" }),
		libraryId: s.blob("library_id", { mode: "buffer" })
			.notNull()
			.references(() => libraries.id, { onDelete: "cascade" }),
		showId: s.blob("show_id", { mode: "buffer" })
			.notNull()
			.references(() => shows.id, { onDelete: "cascade" }),

		// details
		title: s.text("title").notNull(),
	},
	(t) => [
		s.check("media_shows_items_id_length", sql`length(${t.id}) = 16`),
		s.check("media_shows_items_file_id_length", sql`length(${t.fileId}) = 16`),
		s.check("media_shows_items_library_id_length", sql`length(${t.libraryId}) = 16`),
		s.check("media_shows_items_show_id_length", sql`length(${t.showId}) = 16`),
	],
);
export type ShowItem = typeof show_items.$inferSelect;

export const music = s.sqliteTable(
	"media_music",
	{
		// ids
		id: s.blob("id", { mode: "buffer" })
			.primaryKey()
			.notNull(),
		fileId: s.blob("file_id", { mode: "buffer" })
			.notNull()
			.references(() => files.id, { onDelete: "cascade" }),
		libraryId: s.blob("library_id", { mode: "buffer" })
			.notNull()
			.references(() => libraries.id, { onDelete: "cascade" }),
		artistId: s.blob("artist_id", { mode: "buffer" })
			.notNull()
			.references(() => artists.id, { onDelete: "cascade" }),
		albumId: s.blob("album_id", { mode: "buffer" })
			.notNull()
			.references(() => albums.id, { onDelete: "cascade" }),

		// details
		title: s.text("title").notNull(),
	},
	(t) => [
		s.check("media_music_id_length", sql`length(${t.id}) = 16`),
		s.check("media_music_file_id_length", sql`length(${t.fileId}) = 16`),
		s.check("media_music_library_id_length", sql`length(${t.libraryId}) = 16`),
		s.check("media_music_artist_id_length", sql`length(${t.artistId}) = 16`),
		s.check("media_music_album_id_length", sql`length(${t.albumId}) = 16`),
	],
);
export type Music = typeof music.$inferSelect;

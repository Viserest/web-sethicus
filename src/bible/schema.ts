
//
// bible
//  enum Relation: Father, Mother, Son, Daughter
//
//  GLOBAL
//  books:       id, title, author, written
//  chapters:    id, book_id, number
//  verses:      id, chapter_id, language, number, text
//  definitions: id, word_regex, description
//  persons:     id, name, born, died, description, ancestors[ID:RELATION], decendents[ID:RELATION]
//
//  USER | GLOBAL
//  notes:       id, user_id|null, start(verse_id), end(verse_id), title, text, color
//

import { sql } from "drizzle-orm";
import * as s from "drizzle-orm/sqlite-core";

export const books = s.sqliteTable(
	"bible_books",
	{
		// ids
		id: s.blob("id", { mode: "buffer" })
			.primaryKey()
			.notNull(),

		// details
		title: s.text("title").notNull(),
		author: s.text("author").notNull(),
		written: s.text("written").notNull(),
	},
	(t) => [
		s.check("bible_books_id_length", sql`length(${t.id}) = 16`),
	],
);
export type Book = typeof books.$inferSelect;

export const chapters = s.sqliteTable(
	"bible_chapters",
	{
		// ids
		id: s.blob("id", { mode: "buffer" })
			.primaryKey()
			.notNull(),
		bookId: s.blob("book_id", { mode: "buffer" })
			.notNull()
			.references(() => books.id, { onDelete: "cascade" }),

		// details
		number: s.int("number").notNull(),
	},
	(t) => [
		s.check("bible_chapters_id_length", sql`length(${t.id}) = 16`),
		s.check("bible_chapters_book_id_length", sql`length(${t.bookId}) = 16`),
	],
);
export type Chapter = typeof chapters.$inferSelect;

export enum Language {
	English = "en-us",
}

export const verses = s.sqliteTable(
	"bible_verses",
	{
		// ids
		id: s.blob("id", { mode: "buffer" })
			.primaryKey()
			.notNull(),
		chapterId: s.blob("chapter_id", { mode: "buffer" })
			.notNull()
			.references(() => chapters.id, { onDelete: "cascade" }),

		// details
		language: s.text("language").notNull(),
		number: s.int("number").notNull(),
		text: s.text("text").notNull(),
	},
	(t) => [
		s.check("bible_verses_id_length", sql`length(${t.id}) = 16`),
		s.check("bible_verses_chapter_id_length", sql`length(${t.chapterId}) = 16`),
	],
);
export type Verse = typeof verses.$inferSelect;

export const definitions = s.sqliteTable(
	"bible_definitions",
	{
		// ids
		id: s.blob("id", { mode: "buffer" })
			.primaryKey()
			.notNull(),

		// details
		word_regex: s.text("word_regex").notNull(),
		description: s.text("description").notNull(),
	},
	(t) => [
		s.check("bible_definitions_id_length", sql`length(${t.id}) = 16`),
	],
);
export type Definition = typeof definitions.$inferSelect;

export enum Relation {
	Father,
	Mother,
	Son,
	Daughter,
}

export const persons = s.sqliteTable(
	"bible_persons",
	{
		// ids
		id: s.blob("id", { mode: "buffer" })
			.primaryKey()
			.notNull(),

		// details
		name: s.text("name").notNull(),
		born: s.text("born").notNull(),
		died: s.text("died").notNull(),
		description: s.text("description").notNull(),
		ancestors: s.blob("ancestors").notNull(),
		decendents: s.blob("decendents").notNull(),
	},
	(t) => [
		s.check("bible_persons_id_length", sql`length(${t.id}) = 16`),
		s.check("bible_ancestors_length", sql`length(${t.id}) % 18 = 0`),
		s.check("bible_decendents_length", sql`length(${t.id}) % 18 = 0`),
	],
);
export type Person = typeof persons.$inferSelect;

export const notes = s.sqliteTable(
	"bible_notes",
	{
		// ids
		id: s.blob("id", { mode: "buffer" })
			.primaryKey()
			.notNull(),
		userId: s.blob("user_id", { mode: "buffer" })
			.references(() => users.id, { onDelete: "cascade" }),
		startVerseId: s.blob("start_verse_id", { mode: "buffer" })
			.notNull()
			.references(() => verses.id, { onDelete: "cascade" }),
		endVerseId: s.blob("end_verse_id", { mode: "buffer" })
			.references(() => verses.id, { onDelete: "cascade" }),

		// details
		title: s.text("title").notNull(),
		text: s.text("text").notNull(),
		color: s.text("color").notNull(),
	},
	(t) => [
		s.check("bible_notes_id_length", sql`length(${t.id}) = 16`),
		s.check("bible_user_id_length", sql`length(${t.userId}) = 16`),
		s.check("bible_start_verse_id_length", sql`length(${t.startVerseId}) = 16`),
		s.check("bible_end_verse_id_length", sql`length(${t.endVerseId}) = 16`),
	],
);
export type Note = typeof notes.$inferSelect;

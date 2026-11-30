
# sqlite tables

main
bible
  enum Relation: Father, Mother, Son, Daughter

  GLOBAL
  books:       id, title, author, written
  chapters:    id, book_id, number
  verses:      id, chapter_id, language, number, text
  definitions: id, word_regex, description
  persons:     id, name, born, died, description, ancestors[ID:RELATION], decendents[ID:RELATION]
  
  USER | GLOBAL
  notes:       id, user_id|null, start(verse_id), end(verse_id), title, text, color
storage
  directories: id, 
  files:       id, 
media
  movies:      id, file_id, library_id, title
  shows:       id, file_id, library_id, show_id, title
  music:       id, file_id, library_id, artist_id, album_id, title
notes
  notes:       id, user_id, title, text
nutrition
  goals:       id, user_id, params
  meals:       id, user_id, year, month, day
  foods:       id, meal_id
workout
  workouts:    id, user_id, year, month, day
  exercises:   id, user_id|null,
password
  entries:     id, user_id, username, password, notes

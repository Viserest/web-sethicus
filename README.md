
# Sethicus Website

## Todo
- Storage app
	- SCHEMA(dirs)       id:uuid; parent_id:uuid|null; name:text; symlink:text|null;
	- SCHEMA(files)      id:uuid; dir_id:uuid|null; symlink:text|null;
	- SCHEMA(revisions)  id:uuid; file_id:uuid; version:int; hash:int;
	- Stores files in the storage app at "{user}/files"
- Social app
	- Make files from storage app publicly viewable
- Notes app
	- SCHEMA is dirs:files:revisions
	- Stores files in the storage app at "{user}/notes"
- Password app
	- SCHEMA(passwords)  id:uuid; namespace:text; username:text; password:text; url:text;
	- Stores files in the storage app at "{user}/notes/passwords"
- Bible app
	- SCHEMA(notes)      id:uuid; note:text; start:line,column; end:line,column;
	- Stores files in the storage app at "{user}/notes/bible"
- Workout app
	- SCHEMA(workouts)   id:uuid; start:timestamp; end:timestamp;
	- SCHEMA(exercises)  id:uuid; workout_id:uuid; exercise_type:int; unit:int; weight:int; reps:int;
	- Stores files in the storage app at "{user}/notes/workout"
- Nutrition app
	- SCHEMA(macros)     id:uuid; ate_at:timestamp; protein:int; carbs:int; fat:int; calories:int;
	- Stores files in the storage app at "{user}/notes/nutrition"
- Media app
	- SCHEMA is dirs:files:revisions
	- Stores files in the storage app at "{user}/media"
- Youtube frontend app
	- SCHEMA is dirs:files:revisions
	- Stores files in the storage app at "{user}/media/yt"
	- Allows downloads which are stored

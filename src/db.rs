/// ```rust
/// User::select(vec![
///     User::COLUMNS::id,
///     User::COLUMNS::username,
/// ], "id = ? AND deleted_at = NULL")
/// ```
/// `SELECT id, username FROM user WHERE id = ? AND deleted_at = NULL`
pub trait Table {
    fn table_name() -> &'static str;
    /// `CREATE TABLE IF NOT EXISTS {table} ({column:type:options})`
    fn create_table(&self) -> String;
    /// `CREATE TABLE IF NOT EXISTS {table}_new ({column:type:options})`
    /// `DROP TABLE {table}`
    /// `ALTER TABLE {table}_new RENAME TO {table}`
    fn update_table(&self) -> String;
    /// `SELECT {column} FROM {table} WHERE {condition}`
    fn select(&self) -> String;
    /// `INSERT INTO {table} ({column}) VALUES ({value})`
    fn insert_into(&self) -> String;
    /// `UPDATE {table} SET {column = value} WHERE {condition}`
    fn update_set(&self) -> String;
    /// `DELETE FROM {table} WHERE {condition}`
    fn delete_from(&self) -> String;
}

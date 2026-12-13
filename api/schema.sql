-- The database schema. Tables are created at startup if they don't exist;
-- existing tables are never altered, so changes need a manual migration.
-- `periods-api check` reports tables that don't match this file.
--
-- Times are milliseconds since the Unix epoch.
--
-- TODO: `hits` and `events` use `time` as their primary key, so two rows
-- written in the same millisecond would collide. The server gives each row
-- a distinct time; an AUTO_INCREMENT id would remove the need.
-- TODO: the tables name no character set, so they get the server's default:
-- latin1 on MySQL 5.7, where production's tables were created. latin1 holds
-- Western European text only, so a name, period or error report in another
-- alphabet or with emoji can't be stored, and that request fails. (JSON
-- columns are always utf8mb4.) Converting the tables to utf8mb4 fixes this.
-- TODO: `errors.db_id` is a SMALLINT, so the table holds at most 65,535 rows;
-- after that every insert fails. It should be an INT or BIGINT.
-- TODO: `hits.device_id` has no index, so `/v4/thanks-again` scans the table.
-- TODO: `hits` timing columns are SMALLINT (at most 65,535 ms), so slower
-- page loads can't be stored; the server stores NULL for them.

CREATE TABLE IF NOT EXISTS devices (
	device_id VARCHAR(30) PRIMARY KEY,
	time BIGINT UNSIGNED,
	platform VARCHAR(30),
	browser VARCHAR(30),
	user_agent TINYTEXT,
	registered_to VARCHAR(100),
	time_registered BIGINT UNSIGNED
);
CREATE TABLE IF NOT EXISTS users (
	email VARCHAR(100) PRIMARY KEY,
	time BIGINT UNSIGNED,
	first_name VARCHAR(50),
	last_name VARCHAR(50),
	profile_pic VARCHAR(1000),
	school VARCHAR(20),
	theme TINYINT UNSIGNED,
	period_names JSON,
	rooms JSON
);
CREATE TABLE IF NOT EXISTS hits (
	time BIGINT UNSIGNED PRIMARY KEY,
	device_id VARCHAR(30),
	leave_time BIGINT UNSIGNED,
	ip VARCHAR(50),
	pathname VARCHAR(100),
	referrer VARCHAR(100),
	version VARCHAR(20),
	school VARCHAR(20),
	period VARCHAR(100),
	dc SMALLINT UNSIGNED,
	pc SMALLINT UNSIGNED,
	rt SMALLINT UNSIGNED,
	dns SMALLINT UNSIGNED,
	tti SMALLINT UNSIGNED,
	ttfb SMALLINT UNSIGNED,
	user_theme TINYINT UNSIGNED,
	user_period VARCHAR(40)
);
CREATE TABLE IF NOT EXISTS events (
	time BIGINT UNSIGNED PRIMARY KEY,
	email VARCHAR(100),
	event VARCHAR(30),
	item_id VARCHAR(30),
	INDEX(email),
	INDEX(event),
	INDEX(item_id)
);
CREATE TABLE IF NOT EXISTS errors (
	db_id SMALLINT UNSIGNED AUTO_INCREMENT PRIMARY KEY,
	time BIGINT UNSIGNED,
	device_id VARCHAR(30),
	error TEXT
);

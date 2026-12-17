-- Converts tables made before schema.sql named a character set, which got the
-- server's default: latin1 on MySQL 5.7, where production's were made. latin1
-- holds Western European text only; utf8mb4 holds any text, emoji included.
-- Text keeps its meaning; only its bytes change. Afterwards the tables are
-- the ones schema.sql makes, and the database's default is utf8mb4 too.
--
-- Each text column is restated as it is, so it takes the table's new
-- character set and keeps its type. (CONVERT TO CHARACTER SET would make
-- TINYTEXT a TEXT and TEXT a MEDIUMTEXT, even with a MODIFY in the same
-- statement, and the API would then refuse to start; naming the character
-- set on each column would make SHOW CREATE TABLE print it on each.)
--
-- TINYTEXT and TEXT hold bytes, and text outside ASCII takes more of them in
-- utf8mb4, so a value could outgrow its column. MySQL would then refuse that
-- table and leave it as it was, and mysql would stop there; the two tables
-- come first. So first check that this gives 0 and 0:
--
--   SELECT
--     (SELECT COUNT(*) FROM errors WHERE LENGTH(CONVERT(error USING utf8mb4)) > 65535),
--     (SELECT COUNT(*) FROM devices WHERE LENGTH(CONVERT(user_agent USING utf8mb4)) > 255);
--
-- Then run this once, with the API stopped: MySQL copies each table, and
-- writes to a table wait while it does. Start the API only afterwards, so
-- that it connects anew: a connection keeps converting to latin1 in the
-- statements it prepared before.
--
--   mysql periods_io < api/migrate-utf8mb4.sql

ALTER TABLE errors
	DEFAULT CHARACTER SET utf8mb4,
	MODIFY device_id VARCHAR(30),
	MODIFY error TEXT;

ALTER TABLE devices
	DEFAULT CHARACTER SET utf8mb4,
	MODIFY device_id VARCHAR(30) NOT NULL,
	MODIFY platform VARCHAR(30),
	MODIFY browser VARCHAR(30),
	MODIFY user_agent TINYTEXT,
	MODIFY registered_to VARCHAR(100);

ALTER TABLE users
	DEFAULT CHARACTER SET utf8mb4,
	MODIFY email VARCHAR(100) NOT NULL,
	MODIFY first_name VARCHAR(50),
	MODIFY last_name VARCHAR(50),
	MODIFY profile_pic VARCHAR(1000),
	MODIFY school VARCHAR(20);

ALTER TABLE hits
	DEFAULT CHARACTER SET utf8mb4,
	MODIFY device_id VARCHAR(30),
	MODIFY ip VARCHAR(50),
	MODIFY pathname VARCHAR(100),
	MODIFY referrer VARCHAR(100),
	MODIFY version VARCHAR(20),
	MODIFY school VARCHAR(20),
	MODIFY period VARCHAR(100),
	MODIFY user_period VARCHAR(40);

ALTER TABLE events
	DEFAULT CHARACTER SET utf8mb4,
	MODIFY email VARCHAR(100),
	MODIFY event VARCHAR(30),
	MODIFY item_id VARCHAR(30);

-- The default for tables made without naming a character set, in the
-- database mysql was given.
ALTER DATABASE CHARACTER SET utf8mb4;

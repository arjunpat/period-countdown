-- The tables production had before migrate-utf8mb4.sql, as SHOW CREATE
-- TABLE gave them on 2026-12-17 (without errors' next AUTO_INCREMENT). They
-- were made on MySQL 5.7, so in its default character set, latin1.

CREATE TABLE `devices` (
  `device_id` varchar(30) NOT NULL,
  `time` bigint unsigned DEFAULT NULL,
  `platform` varchar(30) DEFAULT NULL,
  `browser` varchar(30) DEFAULT NULL,
  `user_agent` tinytext,
  `registered_to` varchar(100) DEFAULT NULL,
  `time_registered` bigint unsigned DEFAULT NULL,
  PRIMARY KEY (`device_id`)
) ENGINE=InnoDB DEFAULT CHARSET=latin1;

CREATE TABLE `users` (
  `email` varchar(100) NOT NULL,
  `time` bigint unsigned DEFAULT NULL,
  `first_name` varchar(50) DEFAULT NULL,
  `last_name` varchar(50) DEFAULT NULL,
  `profile_pic` varchar(1000) DEFAULT NULL,
  `school` varchar(20) DEFAULT NULL,
  `theme` tinyint unsigned DEFAULT NULL,
  `period_names` json DEFAULT NULL,
  `rooms` json DEFAULT NULL,
  PRIMARY KEY (`email`)
) ENGINE=InnoDB DEFAULT CHARSET=latin1;

CREATE TABLE `hits` (
  `time` bigint unsigned NOT NULL,
  `device_id` varchar(30) DEFAULT NULL,
  `leave_time` bigint unsigned DEFAULT NULL,
  `ip` varchar(50) DEFAULT NULL,
  `pathname` varchar(100) DEFAULT NULL,
  `referrer` varchar(100) DEFAULT NULL,
  `version` varchar(20) DEFAULT NULL,
  `school` varchar(20) DEFAULT NULL,
  `period` varchar(100) DEFAULT NULL,
  `dc` smallint unsigned DEFAULT NULL,
  `pc` smallint unsigned DEFAULT NULL,
  `rt` smallint unsigned DEFAULT NULL,
  `dns` smallint unsigned DEFAULT NULL,
  `tti` smallint unsigned DEFAULT NULL,
  `ttfb` smallint unsigned DEFAULT NULL,
  `user_theme` tinyint unsigned DEFAULT NULL,
  `user_period` varchar(40) DEFAULT NULL,
  PRIMARY KEY (`time`)
) ENGINE=InnoDB DEFAULT CHARSET=latin1;

CREATE TABLE `events` (
  `time` bigint unsigned NOT NULL,
  `email` varchar(100) DEFAULT NULL,
  `event` varchar(30) DEFAULT NULL,
  `item_id` varchar(30) DEFAULT NULL,
  PRIMARY KEY (`time`),
  KEY `email` (`email`),
  KEY `event` (`event`),
  KEY `item_id` (`item_id`)
) ENGINE=InnoDB DEFAULT CHARSET=latin1;

CREATE TABLE `errors` (
  `db_id` smallint unsigned NOT NULL AUTO_INCREMENT,
  `time` bigint unsigned DEFAULT NULL,
  `device_id` varchar(30) DEFAULT NULL,
  `error` text,
  PRIMARY KEY (`db_id`)
) ENGINE=InnoDB DEFAULT CHARSET=latin1;

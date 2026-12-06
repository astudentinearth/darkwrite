-- Your SQL goes here
CREATE TABLE `file`(
	`id` TEXT NOT NULL PRIMARY KEY,
	`path` TEXT NOT NULL,
	`external` BOOL NOT NULL
);

CREATE TABLE `note`(
	`id` TEXT NOT NULL PRIMARY KEY,
	`parent_id` TEXT,
	`kind` TEXT CHECK(kind in ('document', 'database', 'file_alias')) NOT NULL,
	`title` TEXT NOT NULL,
	`icon` TEXT,
	`is_favorite` BOOL NOT NULL,
	`is_trashed` BOOL NOT NULL,
	`created_at` TIMESTAMP NOT NULL,
	`modified_at` TIMESTAMP NOT NULL,
	`trashed_at` TIMESTAMP,
	`order` TEXT NOT NULL,
	`favorite_order` TEXT NOT NULL,
	`attributes` TEXT NOT NULL,
  FOREIGN KEY (`parent_id`) REFERENCES `note`(`id`)
);

CREATE TABLE `note_content`(
	`note_id` TEXT NOT NULL PRIMARY KEY,
	`content` TEXT NOT NULL,
	FOREIGN KEY (`note_id`) REFERENCES `note`(`id`) ON DELETE CASCADE
);

CREATE TABLE `property_value`(
	`property_id` TEXT NOT NULL,
	`note_id` TEXT NOT NULL,
	`value` TEXT NOT NULL,
	PRIMARY KEY(`property_id`, `note_id`),
	FOREIGN KEY (`property_id`) REFERENCES `property`(`id`) ON DELETE CASCADE,
	FOREIGN KEY (`note_id`) REFERENCES `note`(`id`) ON DELETE CASCADE 
);

CREATE TABLE `property`(
	`id` TEXT NOT NULL PRIMARY KEY,
	`name` TEXT NOT NULL,
	`kind` TEXT CHECK(kind in ('text', 'date', 'bool', 'file', 'number')) NOT NULL
);


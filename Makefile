include .env
export

run_migration:
	sqlx migrate run --source ./src/repository/migrations --database-url postgres://$(DB_USER):$(DB_PASSWORD)@$(DB_HOST):$(DB_PORT)/$(DB_NAME)

create_sql_files:
	sqlx migrate add -r --source ./src/repository/migrations $(name)

start:
	cargo run
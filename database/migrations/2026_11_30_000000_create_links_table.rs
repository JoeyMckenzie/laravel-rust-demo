use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("links", |table| {
            table.id();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            table.string("url");
            table.string("title");
            table.string("page_title").nullable();
            table.timestamps();
        })
        .await
}

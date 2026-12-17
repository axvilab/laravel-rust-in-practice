use navis::{Icon, Resource, Table};

use crate::models::Tag;

#[laravel::input(fills = Tag)]
#[validate(anyone)]
#[derive(navis::Fields)]
pub struct StoreTag {
    #[validate(required, max_length(30))]
    pub name: String,
}

pub struct Tags;

#[navis::resource(input = StoreTag, relations(posts))]
impl Resource for Tags {
    type Model = Tag;
    const ICON: Icon = Icon::Tag;
    const SORT: i32 = 3;

    fn table(table: Table<Tag>) -> Table<Tag> {
        table
            .column(Tag::name)
            .searchable()
            .sortable()
            .column(Tag::posts)
            .label("Posts")
            .count()
    }
}

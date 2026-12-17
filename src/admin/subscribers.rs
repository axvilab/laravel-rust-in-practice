use navis::{Direction, Icon, Resource, Table};

use crate::models::Subscriber;

pub struct Subscribers;

#[navis::resource]
impl Resource for Subscribers {
    type Model = Subscriber;
    const ICON: Icon = Icon::Mail;
    const SORT: i32 = 4;

    fn table(table: Table<Subscriber>) -> Table<Subscriber> {
        table
            .column(Subscriber::email)
            .searchable()
            .copyable()
            .column(Subscriber::confirmed_at)
            .label("Confirmed")
            .date()
            .placeholder("Not yet")
            .tab("Confirmed", Subscriber::is_confirmed())
            .tab("Waiting", Subscriber::confirmed_at.is_null())
            .default_sort(Subscriber::created_at, Direction::Descending)
    }
}

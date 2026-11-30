use laravel::model::{Faker, IntoCreate, create, factory};

use super::{Comment, Link, User};

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            password: "password",
        })
    }
}

#[factory(Link)]
pub struct LinkFactory;

impl LinkFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Link> {
        create!(Link {
            title: fake.sentence(),
            url: format!("https://example.com/{}", fake.uuid()),
            user: User::factory(),
        })
    }
}

#[factory(Comment)]
pub struct CommentFactory;

impl CommentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Comment> {
        create!(Comment {
            body: fake.sentence(),
            link: Link::factory(),
            user: User::factory(),
        })
    }
}

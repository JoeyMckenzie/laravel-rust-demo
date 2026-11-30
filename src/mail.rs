use laravel::mail::Mailable;

/// Sent to a link's owner when someone else comments on it.
#[derive(Mailable)]
#[mail(subject = "{commenter} commented on “{link_title}”", view = "mail.new-comment")]
pub struct NewComment {
    pub link_title: String,
    pub commenter: String,
    pub body: String,
    pub url: String,
}

#[derive(Mailable)]
#[mail(subject = "Welcome to Linkboard, {name}", view = "mail.welcome")]
pub struct Welcome {
    pub name: String,
}

#[derive(Mailable)]
#[mail(subject = "Post your first link", view = "mail.first-link-nudge")]
pub struct FirstLinkNudge {
    pub name: String,
    pub url: String,
}

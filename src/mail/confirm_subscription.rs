use laravel::mail::Mailable;

#[derive(Mailable)]
#[mail(subject = "Confirm your subscription", view = "mail.confirm-subscription")]
pub struct ConfirmSubscriptionMail {
    pub url: String,
}

use serde::Deserialize;

pub const STATUSES: [&str; 4] = ["Открыта", "В работе", "Ожидает ответа", "Закрыта"];
pub const PRIORITIES: [&str; 4] = ["Низкий", "Средний", "Высокий", "Критический"];
pub const CATEGORIES: [&str; 5] = [
    "Техническая поддержка",
    "Оплата и счета",
    "Интеграция",
    "Обслуживание",
    "Другое",
];

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(default)]
pub struct AccountDraft {
    pub name: String,
    pub inn: String,
    pub phone: String,
    pub email: String,
    pub website: String,
    pub industry: String,
    pub city: String,
    pub address: String,
    pub owner: String,
    pub description: String,
}

impl AccountDraft {
    pub fn from_account(account: &Account) -> Self {
        Self {
            name: account.name.clone(),
            inn: account.inn.clone(),
            phone: account.phone.clone(),
            email: account.email.clone(),
            website: account.website.clone(),
            industry: account.industry.clone(),
            city: account.city.clone(),
            address: account.address.clone(),
            owner: account.owner.clone(),
            description: account.description.clone(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Account {
    pub id: u32,
    pub name: String,
    pub inn: String,
    pub phone: String,
    pub email: String,
    pub website: String,
    pub industry: String,
    pub city: String,
    pub address: String,
    pub owner: String,
    pub description: String,
    pub created_at: String,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(default)]
pub struct TicketDraft {
    pub account_id: String,
    pub subject: String,
    pub priority: String,
    pub status: String,
    pub category: String,
    pub description: String,
    pub solution: String,
    pub owner: String,
}

impl TicketDraft {
    pub fn from_ticket(ticket: &Ticket) -> Self {
        Self {
            account_id: ticket.account_id.to_string(),
            subject: ticket.subject.clone(),
            priority: ticket.priority.clone(),
            status: ticket.status.clone(),
            category: ticket.category.clone(),
            description: ticket.description.clone(),
            solution: ticket.solution.clone(),
            owner: ticket.owner.clone(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct Ticket {
    pub id: u32,
    pub number: String,
    pub subject: String,
    pub account_id: u32,
    pub status: String,
    pub priority: String,
    pub category: String,
    pub description: String,
    pub solution: String,
    pub owner: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(default)]
pub struct CommentDraft {
    pub body: String,
}

#[derive(Clone, Debug, Deserialize, Default)]
#[serde(default)]
pub struct StatusDraft {
    pub status: String,
}

#[derive(Clone, Debug)]
pub struct Comment {
    pub id: u64,
    pub ticket_id: u32,
    pub author: String,
    pub body: String,
    pub created_at: String,
}

#[derive(Clone, Debug)]
pub struct Activity {
    pub id: u64,
    pub actor: String,
    pub action: String,
    pub target: String,
    pub ticket_id: Option<u32>,
    pub created_at: String,
}

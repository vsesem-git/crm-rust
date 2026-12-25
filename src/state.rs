use std::sync::Arc;

use chrono::Local;
use tokio::sync::RwLock;

use crate::models::{
    Account, AccountDraft, Activity, Comment, Ticket, TicketDraft, CATEGORIES, PRIORITIES, STATUSES,
};

pub type SharedState = Arc<RwLock<AppState>>;

#[derive(Clone, Debug)]
pub struct AppState {
    pub accounts: Vec<Account>,
    pub tickets: Vec<Ticket>,
    pub comments: Vec<Comment>,
    pub activities: Vec<Activity>,
    pub operator: String,
    pub next_account_id: u32,
    pub next_ticket_id: u32,
    pub next_comment_id: u64,
    pub next_activity_id: u64,
}

pub fn shared_state() -> SharedState {
    Arc::new(RwLock::new(AppState::seed()))
}

fn timestamp() -> String {
    Local::now().format("%Y-%m-%d %H:%M").to_string()
}

#[allow(clippy::too_many_arguments)]
fn seed_account(
    id: u32,
    name: &str,
    inn: &str,
    phone: &str,
    email: &str,
    website: &str,
    industry: &str,
    city: &str,
    owner: &str,
    address: &str,
    description: &str,
) -> Account {
    Account {
        id,
        name: name.to_string(),
        inn: inn.to_string(),
        phone: phone.to_string(),
        email: email.to_string(),
        website: website.to_string(),
        industry: industry.to_string(),
        city: city.to_string(),
        address: address.to_string(),
        owner: owner.to_string(),
        description: description.to_string(),
        created_at: "2026-09-12 10:00".to_string(),
    }
}

#[allow(clippy::too_many_arguments)]
fn seed_ticket(
    id: u32,
    subject: &str,
    account_id: u32,
    status: &str,
    priority: &str,
    category: &str,
    description: &str,
    solution: &str,
    owner: &str,
    updated_at: &str,
) -> Ticket {
    Ticket {
        id,
        number: format!("TT-{id:03}"),
        subject: subject.to_string(),
        account_id,
        status: status.to_string(),
        priority: priority.to_string(),
        category: category.to_string(),
        description: description.to_string(),
        solution: solution.to_string(),
        owner: owner.to_string(),
        created_at: "2026-12-01 09:00".to_string(),
        updated_at: updated_at.to_string(),
    }
}

fn seed_comment(
    id: u64,
    ticket_id: u32,
    author: &str,
    body: &str,
    created_at: &str,
) -> Comment {
    Comment {
        id,
        ticket_id,
        author: author.to_string(),
        body: body.to_string(),
        created_at: created_at.to_string(),
    }
}

fn seed_activity(
    id: u64,
    actor: &str,
    action: &str,
    target: &str,
    ticket_id: Option<u32>,
    created_at: &str,
) -> Activity {
    Activity {
        id,
        actor: actor.to_string(),
        action: action.to_string(),
        target: target.to_string(),
        ticket_id,
        created_at: created_at.to_string(),
    }
}

impl AppState {
    pub fn seed() -> Self {
        let accounts = vec![
            seed_account(1, "ООО «Северный ветер»", "7710234567", "+7 (495) 120-45-67", "procurement@severny-veter.ru", "severny-veter.ru", "Логистика", "Москва", "Анна Соколова", "г. Москва, ул. Складочная, 12", "Транспортная компания, обслуживание федеральных клиентов."),
            seed_account(2, "АО «РосТех»", "7703456789", "+7 (812) 340-22-18", "it@rostech.example", "rostech.example", "Промышленность", "Санкт-Петербург", "Игорь Лебедев", "г. Санкт-Петербург, пр. Обуховской Обороны, 18", "Производственная компания с распределённой IT-инфраструктурой."),
            seed_account(3, "ООО «Янтарь»", "4101234567", "+7 (4012) 55-14-08", "info@example.com", "example.com", "Розничная торговля", "Калининград", "Мария Волкова", "г. Калининград, ул. Дарвина, 7", "Сеть магазинов и онлайн-продаж."),
            seed_account(4, "ООО «Волга-Сервис»", "6320987654", "+7 (8362) 44-91-20", "service@volga-service.example", "volga-service.example", "Услуги", "Нижний Новгород", "Павел Орлов", "г. Нижний Новгород, ул. Родионова, 3", "Сервисная компания по обслуживанию оборудования."),
            seed_account(5, "ООО «Сибирь Строй»", "5406123789", "+7 (383) 210-77-44", "construction@sibir-stroy.example", "sibir-stroy.example", "Строительство", "Новосибирск", "Елена Козлова", "г. Новосибирск, ул. Орджоникидзе, 25", "Строительная организация, несколько активных проектов."),
            seed_account(6, "ООО «Юг Агро»", "2312345678", "+7 (861) 220-18-90", "info@ug-agro.example", "ug-agro.example", "Агропромышленность", "Краснодар", "Сергей Никитин", "г. Краснодар, ул. Заречная, 41", "Агрохолдинг с сезонными заявками на поставки."),
            seed_account(7, "ИП Морозов А. В.", "770512345678", "+7 (916) 555-32-10", "a.morozov@example.ru", "morozov.example.ru", "Консалтинг", "Москва", "Анна Соколова", "г. Москва, Ленинский пр., 42, оф. 8", "Независимый консультант и небольшая команда."),
            seed_account(8, "ООО «Балтийская энергетика»", "7802345671", "+7 (812) 640-11-03", "ops@balt-energy.example", "balt-energy.example", "Энергетика", "Санкт-Петербург", "Игорь Лебедев", "г. Санкт-Петербург, наб. реки Мойки, 90", "Эксплуатация объектов энергетической инфраструктуры."),
            seed_account(9, "ООО «ЦентрМед»", "7734567890", "+7 (495) 780-44-12", "support@centrmed.example", "centrmed.example", "Медицина", "Москва", "Мария Волкова", "г. Москва, ул. Полянка, 5", "Частная медицинская клиника."),
            seed_account(10, "ООО «Дальний Восток Логистик»", "2700123456", "+7 (4232) 70-22-15", "logistics@dv-logistic.example", "dv-logistic.example", "Логистика", "Владивосток", "Павел Орлов", "г. Владивосток, ул. Семёновская, 14", "Морские и железнодорожные перевозки."),
        ];

        let tickets = vec![
            seed_ticket(1, "Не работает личный кабинет", 1, "Открыта", "Высокий", "Техническая поддержка", "Сотрудники не могут войти в личный кабинет после обновления браузера. Проверьте доступ и журнал ошибок.", "", "Анна Соколова", "2026-12-25 09:40"),
            seed_ticket(2, "Сверка взаимных расчётов за ноябрь", 2, "В работе", "Средний", "Оплата и счета", "Нужно сверить акты и закрыть разногласия по ноябрьским поставкам.", "Сверка начата, ожидаем подтверждение бухгалтерии клиента.", "Игорь Лебедев", "2026-12-24 18:20"),
            seed_ticket(3, "Подключение второго офиса", 3, "Ожидает ответа", "Низкий", "Интеграция", "Клиент просит подключить новый офис к общей учётной системе.", "Согласован сценарий подключения, ждём данные нового офиса.", "Мария Волкова", "2026-12-24 15:05"),
            seed_ticket(4, "Доставка оборудования на склад", 4, "Закрыта", "Средний", "Обслуживание", "Организовать доставку серверного оборудования на склад клиента.", "Оборудование доставлено, документы переданы в бухгалтерию.", "Павел Орлов", "2026-12-23 12:30"),
            seed_ticket(5, "Ошибка интеграции с 1С", 5, "Открыта", "Критический", "Интеграция", "Обмен данными с 1С останавливается с ошибкой таймаута. Требуется срочная диагностика.", "", "Елена Козлова", "2026-12-25 08:15"),
            seed_ticket(6, "Согласование договора поставки", 6, "В работе", "Высокий", "Оплата и счета", "Согласовать условия поставки сельскохозяйственной продукции на следующий квартал.", "Подготовлена версия договора, ожидается правка юридического отдела.", "Сергей Никитин", "2026-12-22 11:45"),
            seed_ticket(7, "Настройка доступа для бухгалтера", 7, "Ожидает ответа", "Средний", "Интеграция", "Нужно выдать бухгалтеру доступ к документам и отчётам.", "Запрос доступа отправлен, ожидаем подтверждение руководителя.", "Анна Соколова", "2026-12-21 16:10"),
            seed_ticket(8, "Плановое обслуживание серверной", 8, "Закрыта", "Низкий", "Обслуживание", "Плановое техническое обслуживание серверной и резервного копирования.", "Работы выполнены, резервные копии проверены.", "Игорь Лебедев", "2026-12-20 10:00"),
            seed_ticket(9, "Настройка медицинской карты пациента", 9, "Открыта", "Высокий", "Техническая поддержка", "После миграции не отображаются истории обращений в медицинской карте.", "", "Мария Волкова", "2026-12-25 10:05"),
            seed_ticket(10, "Уточнение графика доставок", 10, "В работе", "Средний", "Обслуживание", "Согласовать график доставок на ближайшие две недели.", "График согласован частично, ожидание по порту Владивосток.", "Павел Орлов", "2026-12-19 14:25"),
            seed_ticket(11, "Счёт на дополнительные лицензии", 1, "Ожидает ответа", "Низкий", "Оплата и счета", "Клиент просит выставить счёт на десять дополнительных лицензий.", "Счёт подготовлен, ожидается подтверждение ответственного сотрудника.", "Анна Соколова", "2026-12-18 09:30"),
            seed_ticket(12, "Настройка уведомлений об ошибках", 2, "Открыта", "Средний", "Интеграция", "Настроить уведомления в мессенджер при сбое обмена данными.", "", "Игорь Лебедев", "2026-12-17 13:15"),
            seed_ticket(13, "Поставка расходных материалов", 3, "Закрыта", "Низкий", "Обслуживание", "Заказ расходных материалов для магазинов сети.", "Поставка выполнена, накладные подписаны.", "Мария Волкова", "2026-12-16 11:20"),
            seed_ticket(14, "Инцидент с доступом к API", 5, "В работе", "Критический", "Техническая поддержка", "Внешние системы получают ошибку авторизации при обращении к API.", "Ключи обновлены, проверяем стабильность соединения.", "Елена Козлова", "2026-12-25 07:50"),
            seed_ticket(15, "Обновление реквизитов компании", 8, "Ожидает ответа", "Низкий", "Оплата и счета", "Обновить банковские реквизиты в карточке клиента.", "Новые реквизиты получены, ждём подтверждение от бухгалтерии.", "Игорь Лебедев", "2026-12-15 15:40"),
        ];

        let comments = vec![
            seed_comment(1, 1, "Анна Соколова", "Клиент сообщил, что проблема появилась после обновления браузера. Проверяю журнал ошибок.", "2026-12-25 09:42"),
            seed_comment(2, 1, "Игорь Лебедев", "Добавил тестовый аккаунт, проблема воспроизводится только на старой версии кэша.", "2026-12-25 09:48"),
            seed_comment(3, 2, "Игорь Лебедев", "Акты получены. Начал сверку по позициям, разногласия по двум накладным.", "2026-12-24 18:22"),
            seed_comment(4, 5, "Елена Козлова", "Ошибка воспроизводится на тестовом контуре. Передаю логи в команду интеграции.", "2026-12-25 08:20"),
            seed_comment(5, 5, "Анна Соколова", "Клиент подтвердил, что сбой начался после изменения токена. Срочно нужен статус.", "2026-12-25 08:35"),
            seed_comment(6, 9, "Мария Волкова", "Проверяю миграцию исторических записей и связи с пациентами.", "2026-12-25 10:08"),
            seed_comment(7, 14, "Елена Козлова", "Новые ключи API уже установлены, сейчас тестируем доступ внешних систем.", "2026-12-25 07:55"),
            seed_comment(8, 4, "Павел Орлов", "Оборудование получено, все документы переданы клиенту. Заявку можно закрыть.", "2026-12-23 12:32"),
        ];

        let activities = vec![
            seed_activity(1, "Мария Волкова", "добавила комментарий", "TT-009 · Настройка медицинской карты пациента", Some(9), "2026-12-25 10:08"),
            seed_activity(2, "Анна Соколова", "добавила комментарий", "TT-001 · Не работает личный кабинет", Some(1), "2026-12-25 09:48"),
            seed_activity(3, "Елена Козлова", "обновила статус", "TT-014 · Инцидент с доступом к API", Some(14), "2026-12-25 07:55"),
            seed_activity(4, "Игорь Лебедев", "добавил комментарий", "TT-002 · Сверка взаимных расчётов", Some(2), "2026-12-24 18:22"),
            seed_activity(5, "Павел Орлов", "закрыл заявку", "TT-004 · Доставка оборудования", Some(4), "2026-12-23 12:32"),
            seed_activity(6, "Сергей Никитин", "обновил заявку", "TT-006 · Согласование договора", Some(6), "2026-12-22 11:45"),
            seed_activity(7, "Анна Соколова", "создал заявку", "TT-011 · Счёт на дополнительные лицензии", Some(11), "2026-12-18 09:30"),
        ];

        Self {
            accounts,
            tickets,
            comments,
            activities,
            operator: "Анна Соколова".to_string(),
            next_account_id: 11,
            next_ticket_id: 16,
            next_comment_id: 9,
            next_activity_id: 8,
        }
    }

    pub fn account(&self, id: u32) -> Option<&Account> {
        self.accounts.iter().find(|account| account.id == id)
    }

    pub fn ticket(&self, id: u32) -> Option<&Ticket> {
        self.tickets.iter().find(|ticket| ticket.id == id)
    }

    pub fn tickets_for_account(&self, account_id: u32) -> Vec<Ticket> {
        let mut tickets: Vec<Ticket> = self
            .tickets
            .iter()
            .filter(|ticket| ticket.account_id == account_id)
            .cloned()
            .collect();
        tickets.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        tickets
    }

    pub fn comments_for_ticket(&self, ticket_id: u32) -> Vec<Comment> {
        let mut comments: Vec<Comment> = self
            .comments
            .iter()
            .filter(|comment| comment.ticket_id == ticket_id)
            .cloned()
            .collect();
        comments.sort_by(|a, b| a.created_at.cmp(&b.created_at));
        comments
    }

    pub fn open_account_count(&self, account_id: u32) -> usize {
        self.tickets
            .iter()
            .filter(|ticket| ticket.account_id == account_id && ticket.status.as_str() != "Закрыта")
            .count()
    }

    fn push_activity(
        &mut self,
        actor: &str,
        action: &str,
        target: String,
        ticket_id: Option<u32>,
    ) {
        let activity = Activity {
            id: self.next_activity_id,
            actor: actor.to_string(),
            action: action.to_string(),
            target,
            ticket_id,
            created_at: timestamp(),
        };
        self.next_activity_id += 1;
        self.activities.insert(0, activity);
    }

    pub fn add_account(&mut self, draft: AccountDraft) -> u32 {
        let operator = self.operator.clone();
        let id = self.next_account_id;
        self.next_account_id += 1;
        let name = draft.name.clone();
        self.accounts.push(Account {
            id,
            name: draft.name,
            inn: draft.inn,
            phone: draft.phone,
            email: draft.email,
            website: draft.website,
            industry: draft.industry,
            city: draft.city,
            address: draft.address,
            owner: if draft.owner.is_empty() {
                operator.clone()
            } else {
                draft.owner
            },
            description: draft.description,
            created_at: timestamp(),
        });
        self.push_activity(
            &operator,
            "создал контрагента",
            name,
            None,
        );
        id
    }

    pub fn update_account(&mut self, id: u32, draft: AccountDraft) -> bool {
        let operator = self.operator.clone();
        let Some(index) = self.accounts.iter().position(|account| account.id == id) else {
            return false;
        };
        let name = draft.name.clone();
        let owner = if draft.owner.is_empty() {
            operator.clone()
        } else {
            draft.owner.clone()
        };
        let created_at = self.accounts[index].created_at.clone();
        self.accounts[index] = Account {
            id,
            name: draft.name,
            inn: draft.inn,
            phone: draft.phone,
            email: draft.email,
            website: draft.website,
            industry: draft.industry,
            city: draft.city,
            address: draft.address,
            owner,
            description: draft.description,
            created_at,
        };
        self.push_activity(
            &operator,
            "обновил контрагента",
            name,
            None,
        );
        true
    }

    pub fn add_ticket(&mut self, draft: TicketDraft) -> Result<u32, String> {
        let operator = self.operator.clone();
        let account_id = draft
            .account_id
            .parse::<u32>()
            .map_err(|_| "Выберите корректного контрагента".to_string())?;
        if self.account(account_id).is_none() {
            return Err("Выбранный контрагент не найден".to_string());
        }
        let id = self.next_ticket_id;
        self.next_ticket_id += 1;
        let number = format!("TT-{id:03}");
        let subject = draft.subject.clone();
        let status = if draft.status.is_empty() {
            STATUSES[0].to_string()
        } else {
            draft.status.clone()
        };
        let priority = if draft.priority.is_empty() {
            PRIORITIES[1].to_string()
        } else {
            draft.priority.clone()
        };
        let category = if draft.category.is_empty() {
            CATEGORIES[0].to_string()
        } else {
            draft.category.clone()
        };
        let owner = if draft.owner.is_empty() {
            operator.clone()
        } else {
            draft.owner.clone()
        };
        let now = timestamp();
        self.tickets.push(Ticket {
            id,
            number: number.clone(),
            subject: draft.subject,
            account_id,
            status,
            priority,
            category,
            description: draft.description,
            solution: draft.solution,
            owner,
            created_at: now.clone(),
            updated_at: now,
        });
        self.push_activity(
            &operator,
            "создал заявку",
            format!("{number} · {subject}"),
            Some(id),
        );
        Ok(id)
    }

    pub fn update_ticket(&mut self, id: u32, draft: TicketDraft) -> Result<bool, String> {
        let operator = self.operator.clone();
        let account_id = draft
            .account_id
            .parse::<u32>()
            .map_err(|_| "Выберите корректного контрагента".to_string())?;
        if self.account(account_id).is_none() {
            return Err("Выбранный контрагент не найден".to_string());
        }
        let Some(index) = self.tickets.iter().position(|ticket| ticket.id == id) else {
            return Ok(false);
        };
        let number = self.tickets[index].number.clone();
        let subject = draft.subject.clone();
        let now = timestamp();
        let created_at = self.tickets[index].created_at.clone();
        self.tickets[index] = Ticket {
            id,
            number: number.clone(),
            subject: draft.subject,
            account_id,
            status: if draft.status.is_empty() {
                STATUSES[0].to_string()
            } else {
                draft.status
            },
            priority: if draft.priority.is_empty() {
                PRIORITIES[1].to_string()
            } else {
                draft.priority
            },
            category: if draft.category.is_empty() {
                CATEGORIES[0].to_string()
            } else {
                draft.category
            },
            description: draft.description,
            solution: draft.solution,
            owner: if draft.owner.is_empty() {
                operator.clone()
            } else {
                draft.owner
            },
            created_at,
            updated_at: now,
        };
        self.push_activity(
            &operator,
            "обновил заявку",
            format!("{number} · {subject}"),
            Some(id),
        );
        Ok(true)
    }

    pub fn set_ticket_status(&mut self, id: u32, status: &str) -> Result<bool, String> {
        let operator = self.operator.clone();
        if !STATUSES.contains(&status) {
            return Err("Неизвестный статус заявки".to_string());
        }
        let Some(index) = self.tickets.iter().position(|ticket| ticket.id == id) else {
            return Ok(false);
        };
        let number = self.tickets[index].number.clone();
        let subject = self.tickets[index].subject.clone();
        self.tickets[index].status = status.to_string();
        self.tickets[index].updated_at = timestamp();
        self.push_activity(
            &operator,
            "изменил статус заявки",
            format!("{number} · {subject} → {status}"),
            Some(id),
        );
        Ok(true)
    }

    pub fn add_comment(&mut self, ticket_id: u32, body: &str) -> Option<Comment> {
        let operator = self.operator.clone();
        let index = self.tickets.iter().position(|ticket| ticket.id == ticket_id)?;
        let number = self.tickets[index].number.clone();
        let subject = self.tickets[index].subject.clone();
        let comment = Comment {
            id: self.next_comment_id,
            ticket_id,
            author: operator.clone(),
            body: body.to_string(),
            created_at: timestamp(),
        };
        self.next_comment_id += 1;
        self.tickets[index].updated_at = timestamp();
        self.comments.push(comment.clone());
        self.push_activity(
            &operator,
            "добавил комментарий",
            format!("{number} · {subject}"),
            Some(ticket_id),
        );
        Some(comment)
    }
}

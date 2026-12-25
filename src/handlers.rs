use askama::Template;
use axum::{
    extract::{Form, Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Redirect, Response},
    Html,
};
use serde::Deserialize;

use crate::{
    models::{
        Account, AccountDraft, Comment, CommentDraft, Ticket, TicketDraft, StatusDraft, CATEGORIES,
        PRIORITIES, STATUSES,
    },
    state::{AppState, SharedState},
};

const ACCOUNTS_PAGE_SIZE: usize = 6;
const TICKETS_PAGE_SIZE: usize = 8;

pub(crate) type HandlerResult = Result<Response, StatusCode>;

#[derive(Clone, Debug)]
struct SelectOption {
    value: String,
    selected: bool,
}

#[derive(Clone, Debug)]
struct AccountRow {
    id: u32,
    name: String,
    phone: String,
    website: String,
    city: String,
    owner: String,
    open_tickets: usize,
}

#[derive(Clone, Debug)]
struct TicketRow {
    id: u32,
    number: String,
    subject: String,
    account_id: u32,
    account_name: String,
    status: String,
    status_class: String,
    priority: String,
    priority_class: String,
    category: String,
    updated_at: String,
}

#[derive(Clone, Debug)]
struct ActivityRow {
    actor: String,
    action: String,
    target: String,
    ticket_id: u32,
    has_ticket: bool,
    created_at: String,
}

#[derive(Clone, Debug)]
struct StatCard {
    label: String,
    count: usize,
    percent: usize,
    color: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub(crate) struct AccountsQuery {
    q: String,
    page: usize,
    sort: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub(crate) struct TicketsQuery {
    q: String,
    status: String,
    priority: String,
    page: usize,
    sort: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub(crate) struct TabQuery {
    tab: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub(crate) struct NewTicketQuery {
    account_id: String,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default)]
pub(crate) struct SearchQuery {
    q: String,
}

#[derive(Clone, Debug)]
struct AccountsViewData {
    rows: Vec<AccountRow>,
    total: usize,
    page: usize,
    total_pages: usize,
    q: String,
    sort: String,
    has_previous: bool,
    has_next: bool,
    previous_page: usize,
    next_page: usize,
}

#[derive(Clone, Debug)]
struct TicketsViewData {
    rows: Vec<TicketRow>,
    total: usize,
    page: usize,
    total_pages: usize,
    q: String,
    status: String,
    priority: String,
    sort: String,
    status_filter_options: Vec<SelectOption>,
    priority_filter_options: Vec<SelectOption>,
    has_previous: bool,
    has_next: bool,
    previous_page: usize,
    next_page: usize,
}

#[derive(Clone, Debug)]
struct AccountViewData {
    account: Account,
    form: AccountDraft,
    tickets: Vec<TicketRow>,
    comments: Vec<Comment>,
    is_summary: bool,
    is_details: bool,
    is_tickets: bool,
    open_count: usize,
    has_quick_ticket: bool,
    quick_ticket_id: u32,
}

#[derive(Clone, Debug)]
struct TicketViewData {
    ticket: Ticket,
    account: Account,
    comments: Vec<Comment>,
    status_options: Vec<SelectOption>,
    status_class: String,
    priority_class: String,
    is_summary: bool,
    is_details: bool,
}

#[derive(Template)]
#[template(path = "dashboard.html")]
struct DashboardTemplate {
    stats: Vec<StatCard>,
    recent_tickets: Vec<TicketRow>,
    activities: Vec<ActivityRow>,
    total_accounts: usize,
    total_tickets: usize,
}

#[derive(Template)]
#[template(path = "accounts_list.html")]
struct AccountsListTemplate {
    data: AccountsViewData,
}

#[derive(Template)]
#[template(path = "accounts_table.html")]
struct AccountsTableTemplate {
    data: AccountsViewData,
}

#[derive(Template)]
#[template(path = "account_form.html")]
struct AccountFormTemplate {
    form: AccountDraft,
    action: String,
    is_edit: bool,
    has_error: bool,
    error: String,
}

#[derive(Template)]
#[template(path = "account_detail.html")]
struct AccountDetailTemplate {
    data: AccountViewData,
}

#[derive(Template)]
#[template(path = "account_tab_content.html")]
struct AccountTabTemplate {
    data: AccountViewData,
}

#[derive(Template)]
#[template(path = "tickets_list.html")]
struct TicketsListTemplate {
    data: TicketsViewData,
}

#[derive(Template)]
#[template(path = "ticket_form.html")]
struct TicketFormTemplate {
    form: TicketDraft,
    accounts: Vec<AccountOption>,
    status_options: Vec<SelectOption>,
    priority_options: Vec<SelectOption>,
    category_options: Vec<SelectOption>,
    action: String,
    is_edit: bool,
    has_error: bool,
    error: String,
}

#[derive(Clone, Debug)]
struct AccountOption {
    id: u32,
    name: String,
    selected: bool,
}

#[derive(Template)]
#[template(path = "ticket_detail.html")]
struct TicketDetailTemplate {
    data: TicketViewData,
}

#[derive(Template)]
#[template(path = "ticket_tab_content.html")]
struct TicketTabTemplate {
    data: TicketViewData,
}

#[derive(Template)]
#[template(path = "status_badge.html")]
struct StatusBadgeTemplate {
    status: String,
    status_class: String,
}

#[derive(Template)]
#[template(path = "comment.html")]
struct CommentTemplate {
    comment: Comment,
}

#[derive(Template)]
#[template(path = "search.html")]
struct SearchTemplate {
    q: String,
    accounts: Vec<AccountRow>,
    tickets: Vec<TicketRow>,
    has_query: bool,
}

fn render<T: Template>(template: T) -> HandlerResult {
    let rendered = template.render().map_err(|error| {
        eprintln!("Template rendering error: {error}");
        StatusCode::INTERNAL_SERVER_ERROR
    })?;
    Ok(Html(rendered).into_response())
}

fn redirect(path: String) -> HandlerResult {
    Ok(Redirect::to(&path).into_response())
}

fn not_found() -> Response {
    (StatusCode::NOT_FOUND, "Запись не найдена").into_response()
}

fn status_class(status: &str) -> String {
    match status {
        "Открыта" => "badge-open",
        "В работе" => "badge-progress",
        "Ожидает ответа" => "badge-waiting",
        "Закрыта" => "badge-closed",
        _ => "badge-neutral",
    }
    .to_string()
}

fn priority_class(priority: &str) -> String {
    match priority {
        "Низкий" => "priority-low",
        "Средний" => "priority-medium",
        "Высокий" => "priority-high",
        "Критический" => "priority-critical",
        _ => "priority-medium",
    }
    .to_string()
}

fn select_options(values: &[&str], selected: &str) -> Vec<SelectOption> {
    values
        .iter()
        .map(|value| SelectOption {
            value: (*value).to_string(),
            selected: *value == selected,
        })
        .collect()
}

fn ticket_row(state: &AppState, ticket: &Ticket) -> TicketRow {
    TicketRow {
        id: ticket.id,
        number: ticket.number.clone(),
        subject: ticket.subject.clone(),
        account_id: ticket.account_id,
        account_name: state
            .account(ticket.account_id)
            .map(|account| account.name.clone())
            .unwrap_or_else(|| "Контрагент не найден".to_string()),
        status: ticket.status.clone(),
        status_class: status_class(&ticket.status),
        priority: ticket.priority.clone(),
        priority_class: priority_class(&ticket.priority),
        category: ticket.category.clone(),
        updated_at: ticket.updated_at.clone(),
    }
}

fn activity_row(activity: &crate::models::Activity) -> ActivityRow {
    ActivityRow {
        actor: activity.actor.clone(),
        action: activity.action.clone(),
        target: activity.target.clone(),
        ticket_id: activity.ticket_id.unwrap_or_default(),
        has_ticket: activity.ticket_id.is_some(),
        created_at: activity.created_at.clone(),
    }
}

fn build_accounts_data(state: &AppState, query: &AccountsQuery) -> AccountsViewData {
    let needle = query.q.trim().to_lowercase();
    let mut accounts: Vec<Account> = state
        .accounts
        .iter()
        .filter(|account| {
            needle.is_empty()
                || account.name.to_lowercase().contains(needle.as_str())
                || account.inn.contains(needle.as_str())
                || account.phone.contains(needle.as_str())
                || account.city.to_lowercase().contains(needle.as_str())
                || account.owner.to_lowercase().contains(needle.as_str())
        })
        .cloned()
        .collect();
    match query.sort.as_str() {
        "city" => accounts.sort_by(|a, b| a.city.cmp(&b.city).then(a.name.cmp(&b.name))),
        "owner" => accounts.sort_by(|a, b| a.owner.cmp(&b.owner).then(a.name.cmp(&b.name))),
        "phone" => accounts.sort_by(|a, b| a.phone.cmp(&b.phone).then(a.name.cmp(&b.name))),
        _ => accounts.sort_by(|a, b| a.name.cmp(&b.name)),
    }
    let total = accounts.len();
    let total_pages = ((total + ACCOUNTS_PAGE_SIZE - 1) / ACCOUNTS_PAGE_SIZE).max(1);
    let page = query.page.max(1).min(total_pages);
    let rows = accounts
        .into_iter()
        .skip((page - 1) * ACCOUNTS_PAGE_SIZE)
        .take(ACCOUNTS_PAGE_SIZE)
        .map(|account| AccountRow {
            open_tickets: state.open_account_count(account.id),
            id: account.id,
            name: account.name,
            phone: account.phone,
            website: account.website,
            city: account.city,
            owner: account.owner,
        })
        .collect();
    AccountsViewData {
        rows,
        total,
        page,
        total_pages,
        q: query.q.clone(),
        sort: if query.sort.is_empty() {
            "name".to_string()
        } else {
            query.sort.clone()
        },
        has_previous: page > 1,
        has_next: page < total_pages,
        previous_page: page.saturating_sub(1),
        next_page: page + 1,
    }
}

fn build_tickets_data(state: &AppState, query: &TicketsQuery) -> TicketsViewData {
    let needle = query.q.trim().to_lowercase();
    let mut tickets: Vec<Ticket> = state
        .tickets
        .iter()
        .filter(|ticket| {
            (query.status.is_empty() || ticket.status.as_str() == query.status.as_str())
                && (query.priority.is_empty() || ticket.priority.as_str() == query.priority.as_str())
                && (needle.is_empty()
                    || ticket.number.to_lowercase().contains(needle.as_str())
                    || ticket.subject.to_lowercase().contains(needle.as_str())
                    || ticket.description.to_lowercase().contains(needle.as_str())
                    || state
                        .account(ticket.account_id)
                        .map(|account| account.name.to_lowercase().contains(needle.as_str()))
                        .unwrap_or(false))
        })
        .cloned()
        .collect();
    match query.sort.as_str() {
        "number" => tickets.sort_by(|a, b| a.number.cmp(&b.number)),
        "priority" => tickets.sort_by(|a, b| {
            let rank = |priority: &str| match priority {
                "Критический" => 0,
                "Высокий" => 1,
                "Средний" => 2,
                _ => 3,
            };
            rank(&a.priority)
                .cmp(&rank(&b.priority))
                .then(b.updated_at.cmp(&a.updated_at))
        }),
        _ => tickets.sort_by(|a, b| b.updated_at.cmp(&a.updated_at)),
    }
    let total = tickets.len();
    let total_pages = ((total + TICKETS_PAGE_SIZE - 1) / TICKETS_PAGE_SIZE).max(1);
    let page = query.page.max(1).min(total_pages);
    let rows = tickets
        .into_iter()
        .skip((page - 1) * TICKETS_PAGE_SIZE)
        .take(TICKETS_PAGE_SIZE)
        .map(|ticket| ticket_row(state, &ticket))
        .collect();
    TicketsViewData {
        rows,
        total,
        page,
        total_pages,
        q: query.q.clone(),
        status: query.status.clone(),
        priority: query.priority.clone(),
        sort: if query.sort.is_empty() {
            "updated".to_string()
        } else {
            query.sort.clone()
        },
        status_filter_options: select_options(&STATUSES, &query.status),
        priority_filter_options: select_options(&PRIORITIES, &query.priority),
        has_previous: page > 1,
        has_next: page < total_pages,
        previous_page: page.saturating_sub(1),
        next_page: page + 1,
    }
}

fn account_data(state: &AppState, account: &Account, tab: &str) -> AccountViewData {
    let tab = match tab {
        "details" => "details",
        "tickets" => "tickets",
        _ => "summary",
    };
    let tickets = state.tickets_for_account(account.id);
    let ticket_rows = tickets.iter().map(|ticket| ticket_row(state, ticket)).collect();
    let comments = state
        .comments
        .iter()
        .filter(|comment| {
            tickets
                .iter()
                .any(|ticket| ticket.id == comment.ticket_id)
        })
        .rev()
        .take(4)
        .cloned()
        .collect();
    let quick_ticket = tickets.first();
    AccountViewData {
        account: account.clone(),
        form: AccountDraft::from_account(account),
        tickets: ticket_rows,
        comments,
        is_summary: tab == "summary",
        is_details: tab == "details",
        is_tickets: tab == "tickets",
        open_count: state.open_account_count(account.id),
        has_quick_ticket: quick_ticket.is_some(),
        quick_ticket_id: quick_ticket.map(|ticket| ticket.id).unwrap_or_default(),
    }
}

fn ticket_data(state: &AppState, ticket: &Ticket, tab: &str) -> Option<TicketViewData> {
    let account = state.account(ticket.account_id)?.clone();
    let tab = if tab == "details" { "details" } else { "summary" };
    Some(TicketViewData {
        ticket: ticket.clone(),
        account,
        comments: state.comments_for_ticket(ticket.id),
        status_options: select_options(&STATUSES, &ticket.status),
        status_class: status_class(&ticket.status),
        priority_class: priority_class(&ticket.priority),
        is_summary: tab == "summary",
        is_details: tab == "details",
    })
}

fn account_form_response(
    form: AccountDraft,
    action: String,
    is_edit: bool,
    error: String,
) -> HandlerResult {
    let has_error = !error.is_empty();
    render(AccountFormTemplate {
        form,
        action,
        is_edit,
        has_error,
        error,
    })
}

fn ticket_form_response(
    state: &AppState,
    form: TicketDraft,
    action: String,
    is_edit: bool,
    error: String,
) -> HandlerResult {
    let has_error = !error.is_empty();
    let accounts = state
        .accounts
        .iter()
        .map(|account| AccountOption {
            id: account.id,
            name: account.name.clone(),
            selected: account.id.to_string().as_str() == form.account_id.as_str(),
        })
        .collect();
    render(TicketFormTemplate {
        status_options: select_options(&STATUSES, &form.status),
        priority_options: select_options(&PRIORITIES, &form.priority),
        category_options: select_options(&CATEGORIES, &form.category),
        form,
        accounts,
        action,
        is_edit,
        has_error,
        error,
    })
}

fn valid_choice(value: &str, choices: &[&str]) -> bool {
    value.is_empty() || choices.iter().any(|choice| *choice == value)
}

pub(crate) async fn dashboard(State(state): State<SharedState>) -> HandlerResult {
    let state = state.read().await;
    let total_tickets = state.tickets.len();
    let stats = STATUSES
        .iter()
        .map(|status| {
            let count = state
                .tickets
                .iter()
                .filter(|ticket| ticket.status.as_str() == *status)
                .count();
            let color = match *status {
                "Открыта" => "#e11d48",
                "В работе" => "#2563eb",
                "Ожидает ответа" => "#d97706",
                _ => "#059669",
            };
            StatCard {
                label: (*status).to_string(),
                count,
                percent: if total_tickets == 0 {
                    0
                } else {
                    count * 100 / total_tickets
                },
                color: color.to_string(),
            }
        })
        .collect();
    let mut recent = state.tickets.clone();
    recent.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
    let recent_tickets = recent
        .iter()
        .filter(|ticket| ticket.status != "Закрыта")
        .take(5)
        .map(|ticket| ticket_row(&state, ticket))
        .collect();
    let activities = state.activities.iter().take(7).map(activity_row).collect();
    render(DashboardTemplate {
        stats,
        recent_tickets,
        activities,
        total_accounts: state.accounts.len(),
        total_tickets,
    })
}

pub(crate) async fn accounts_list(
    State(state): State<SharedState>,
    Query(query): Query<AccountsQuery>,
) -> HandlerResult {
    let state = state.read().await;
    let data = build_accounts_data(&state, &query);
    render(AccountsListTemplate { data })
}

pub(crate) async fn accounts_search(
    State(state): State<SharedState>,
    Query(query): Query<AccountsQuery>,
) -> HandlerResult {
    let state = state.read().await;
    let data = build_accounts_data(&state, &query);
    render(AccountsTableTemplate { data })
}

pub(crate) async fn account_new() -> HandlerResult {
    account_form_response(AccountDraft::default(), "/accounts".to_string(), false, String::new())
}

pub(crate) async fn account_edit(
    State(state): State<SharedState>,
    Path(id): Path<u32>,
) -> HandlerResult {
    let state = state.read().await;
    let Some(account) = state.account(id).cloned() else {
        return Ok(not_found());
    };
    account_form_response(
        AccountDraft::from_account(&account),
        format!("/accounts/{id}/update"),
        true,
        String::new(),
    )
}

pub(crate) async fn account_create(
    State(state): State<SharedState>,
    Form(form): Form<AccountDraft>,
) -> HandlerResult {
    if form.name.trim().is_empty() {
        return account_form_response(
            form,
            "/accounts".to_string(),
            false,
            "Укажите название компании".to_string(),
        );
    }
    let id = state.write().await.add_account(form);
    redirect(format!("/accounts/{id}"))
}

pub(crate) async fn account_update(
    State(state): State<SharedState>,
    Path(id): Path<u32>,
    Form(form): Form<AccountDraft>,
) -> HandlerResult {
    if form.name.trim().is_empty() {
        return account_form_response(
            form,
            format!("/accounts/{id}/update"),
            true,
            "Укажите название компании".to_string(),
        );
    }
    let updated = state.write().await.update_account(id, form);
    if !updated {
        return Ok(not_found());
    }
    redirect(format!("/accounts/{id}?tab=details"))
}

pub(crate) async fn account_detail(
    State(state): State<SharedState>,
    Path(id): Path<u32>,
    Query(query): Query<TabQuery>,
) -> HandlerResult {
    let state = state.read().await;
    let Some(account) = state.account(id).cloned() else {
        return Ok(not_found());
    };
    let data = account_data(&state, &account, &query.tab);
    render(AccountDetailTemplate { data })
}

pub(crate) async fn account_tab(
    State(state): State<SharedState>,
    Path(id): Path<u32>,
    Query(query): Query<TabQuery>,
) -> HandlerResult {
    let state = state.read().await;
    let Some(account) = state.account(id).cloned() else {
        return Ok(not_found());
    };
    let data = account_data(&state, &account, &query.tab);
    render(AccountTabTemplate { data })
}

pub(crate) async fn tickets_list(
    State(state): State<SharedState>,
    Query(query): Query<TicketsQuery>,
) -> HandlerResult {
    let state = state.read().await;
    let data = build_tickets_data(&state, &query);
    render(TicketsListTemplate { data })
}

pub(crate) async fn ticket_new(
    State(state): State<SharedState>,
    Query(query): Query<NewTicketQuery>,
) -> HandlerResult {
    let state = state.read().await;
    let form = TicketDraft {
        account_id: query.account_id,
        status: STATUSES[0].to_string(),
        priority: PRIORITIES[1].to_string(),
        category: CATEGORIES[0].to_string(),
        owner: state.operator.clone(),
        ..TicketDraft::default()
    };
    ticket_form_response(&state, form, "/tickets".to_string(), false, String::new())
}

pub(crate) async fn ticket_edit(
    State(state): State<SharedState>,
    Path(id): Path<u32>,
) -> HandlerResult {
    let state = state.read().await;
    let Some(ticket) = state.ticket(id).cloned() else {
        return Ok(not_found());
    };
    ticket_form_response(
        &state,
        TicketDraft::from_ticket(&ticket),
        format!("/tickets/{id}/update"),
        true,
        String::new(),
    )
}

pub(crate) async fn ticket_create(
    State(state): State<SharedState>,
    Form(form): Form<TicketDraft>,
) -> HandlerResult {
    let error = if form.subject.trim().is_empty() {
        Some("Укажите тему заявки".to_string())
    } else if !valid_choice(&form.status, &STATUSES) {
        Some("Выберите корректный статус".to_string())
    } else if !valid_choice(&form.priority, &PRIORITIES) {
        Some("Выберите корректный приоритет".to_string())
    } else if !valid_choice(&form.category, &CATEGORIES) {
        Some("Выберите корректную категорию".to_string())
    } else {
        None
    };
    if let Some(error) = error {
        let state = state.read().await;
        return ticket_form_response(&state, form, "/tickets".to_string(), false, error);
    }
    let result = {
        let mut state = state.write().await;
        state.add_ticket(form.clone())
    };
    match result {
        Ok(id) => redirect(format!("/tickets/{id}")),
        Err(error) => {
            let state = state.read().await;
            ticket_form_response(&state, form, "/tickets".to_string(), false, error)
        }
    }
}

pub(crate) async fn ticket_update(
    State(state): State<SharedState>,
    Path(id): Path<u32>,
    Form(form): Form<TicketDraft>,
) -> HandlerResult {
    if form.subject.trim().is_empty() {
        let state = state.read().await;
        return ticket_form_response(
            &state,
            form,
            format!("/tickets/{id}/update"),
            true,
            "Укажите тему заявки".to_string(),
        );
    }
    let result = {
        let mut state = state.write().await;
        state.update_ticket(id, form.clone())
    };
    match result {
        Ok(true) => redirect(format!("/tickets/{id}?tab=details")),
        Ok(false) => Ok(not_found()),
        Err(error) => {
            let state = state.read().await;
            ticket_form_response(
                &state,
                form,
                format!("/tickets/{id}/update"),
                true,
                error,
            )
        }
    }
}

pub(crate) async fn ticket_detail(
    State(state): State<SharedState>,
    Path(id): Path<u32>,
    Query(query): Query<TabQuery>,
) -> HandlerResult {
    let state = state.read().await;
    let Some(ticket) = state.ticket(id).cloned() else {
        return Ok(not_found());
    };
    let Some(data) = ticket_data(&state, &ticket, &query.tab) else {
        return Ok(not_found());
    };
    render(TicketDetailTemplate { data })
}

pub(crate) async fn ticket_tab(
    State(state): State<SharedState>,
    Path(id): Path<u32>,
    Query(query): Query<TabQuery>,
) -> HandlerResult {
    let state = state.read().await;
    let Some(ticket) = state.ticket(id).cloned() else {
        return Ok(not_found());
    };
    let Some(data) = ticket_data(&state, &ticket, &query.tab) else {
        return Ok(not_found());
    };
    render(TicketTabTemplate { data })
}

pub(crate) async fn ticket_status(
    State(state): State<SharedState>,
    Path(id): Path<u32>,
    Form(form): Form<StatusDraft>,
) -> HandlerResult {
    let mut state = state.write().await;
    match state.set_ticket_status(id, &form.status) {
        Ok(true) => {
            let ticket = state.ticket(id).cloned().ok_or(StatusCode::NOT_FOUND)?;
            let css_class = status_class(&ticket.status);
            render(StatusBadgeTemplate {
                status: ticket.status,
                status_class: css_class,
            })
        }
        Ok(false) => Ok(not_found()),
        Err(error) => Ok((StatusCode::BAD_REQUEST, error).into_response()),
    }
}

pub(crate) async fn ticket_comment(
    State(state): State<SharedState>,
    Path(id): Path<u32>,
    Form(form): Form<CommentDraft>,
) -> HandlerResult {
    if form.body.trim().is_empty() {
        return Ok((StatusCode::BAD_REQUEST, "Комментарий не может быть пустым").into_response());
    }
    let comment = state
        .write()
        .await
        .add_comment(id, form.body.trim())
        .ok_or(StatusCode::NOT_FOUND)?;
    render(CommentTemplate { comment })
}

pub(crate) async fn search(
    State(state): State<SharedState>,
    Query(query): Query<SearchQuery>,
) -> HandlerResult {
    let state = state.read().await;
    let needle = query.q.trim().to_lowercase();
    let has_query = !needle.is_empty();
    let accounts = if has_query {
        state
            .accounts
            .iter()
            .filter(|account| {
                account.name.to_lowercase().contains(needle.as_str())
                    || account.inn.contains(needle.as_str())
                    || account.phone.contains(needle.as_str())
                    || account.city.to_lowercase().contains(needle.as_str())
            })
            .take(8)
            .map(|account| AccountRow {
                id: account.id,
                name: account.name.clone(),
                phone: account.phone.clone(),
                website: account.website.clone(),
                city: account.city.clone(),
                owner: account.owner.clone(),
                open_tickets: state.open_account_count(account.id),
            })
            .collect()
    } else {
        Vec::new()
    };
    let tickets = if has_query {
        state
            .tickets
            .iter()
            .filter(|ticket| {
                ticket.number.to_lowercase().contains(needle.as_str())
                    || ticket.subject.to_lowercase().contains(needle.as_str())
                    || ticket.description.to_lowercase().contains(needle.as_str())
            })
            .take(8)
            .map(|ticket| ticket_row(&state, ticket))
            .collect()
    } else {
        Vec::new()
    };
    render(SearchTemplate {
        q: query.q,
        accounts,
        tickets,
        has_query,
    })
}

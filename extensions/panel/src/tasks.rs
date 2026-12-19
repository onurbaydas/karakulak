//! Task manager page (tasks.html): system load and the user's programs.
//! Programs the system needs are listed apart, without buttons.

use std::time::Duration;

use karakulak_browser::t;
use leptos::prelude::*;
use serde::Deserialize;

use crate::run;
use crate::ui::{Toasts, icon, loading};

#[derive(Clone, Deserialize)]
struct Usage {
    used: u64,
    total: u64,
}

#[derive(Clone, Deserialize)]
struct Process {
    pid: u64,
    name: String,
    cpu: f64,
    memory: u64,
    #[serde(default)]
    system: bool,
}

#[derive(Clone, Deserialize)]
struct Overview {
    cpu: f64,
    memory: Usage,
    disk: Usage,
    processes: Vec<Process>,
}

fn gb(bytes: u64) -> String {
    format!("{:.1} GB", bytes as f64 / f64::from(1u32 << 30))
}

fn mb(bytes: u64) -> String {
    format!("{:.0} MB", bytes as f64 / f64::from(1u32 << 20))
}

fn share(part: f64) -> String {
    let p = (part * 100.0).round();
    if karakulak_browser::turkish() { format!("%{p:.0}") } else { format!("{p:.0}%") }
}

/// A labelled bar for a 0..1 share; it turns red near full.
fn meter(icon_name: &'static str, label: &'static str, part: f64, text: String) -> impl IntoView {
    let width = format!("width: {:.0}%", (part * 100.0).clamp(0.0, 100.0));
    view! {
        <div class="meter card" class:high={part > 0.9}>
            <div class="meter-head">
                {icon(icon_name)}
                <span>{label}</span>
                <strong>{share(part)}</strong>
            </div>
            <div class="track"><div class="fill" style=width></div></div>
            <small class="hint">{text}</small>
        </div>
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Sort {
    Name,
    Cpu,
    Memory,
}

#[component]
pub fn Tasks() -> impl IntoView {
    let (error, set_error) = signal(String::new());
    let overview = RwSignal::new(None::<Overview>);
    let refresh = move || run::<Overview>("tasks", vec![], set_error, move |o| overview.set(o));
    refresh();
    set_interval(refresh, Duration::from_secs(2));
    let sort = RwSignal::new(Sort::Cpu);
    let query = RwSignal::new(String::new());
    let show_system = RwSignal::new(false);
    // Force quit asks once more: the pid whose button is armed.
    let armed = RwSignal::new(None::<u64>);

    let stop = move |pid: u64, force: bool| {
        armed.set(None);
        run::<()>("task-stop", vec![("pid", (pid as f64).into()), ("force", force.into())], set_error, move |_| refresh());
    };

    let listed = move |system: bool| {
        let q = query.get().to_lowercase();
        let mut list: Vec<Process> = overview
            .get()
            .map(|o| o.processes)
            .unwrap_or_default()
            .into_iter()
            .filter(|p| p.system == system && p.name.to_lowercase().contains(&q))
            .collect();
        match sort.get() {
            Sort::Name => list.sort_by_key(|p| p.name.to_lowercase()),
            Sort::Cpu => list.sort_by(|a, b| b.cpu.total_cmp(&a.cpu)),
            Sort::Memory => list.sort_by_key(|p| std::cmp::Reverse(p.memory)),
        }
        list
    };

    let header = move |label: &'static str, by: Sort, class: &'static str| {
        view! {
            <th class=class aria-sort=move || if sort.get() == by { "descending" } else { "none" }>
                <button class="ghost sort" class:current=move || sort.get() == by on:click=move |_| sort.set(by)>
                    {label}
                    <Show when=move || sort.get() == by>{icon("chevron-down")}</Show>
                </button>
            </th>
        }
    };

    let table = move |system: bool| {
        view! {
            <table>
                <thead>
                    <tr>
                        {header(t("Program", "Program"), Sort::Name, "")}
                        {header(t("İşlemci", "CPU"), Sort::Cpu, "num")}
                        {header(t("Bellek", "Memory"), Sort::Memory, "num")}
                        {(!system).then(|| view! { <th></th> })}
                    </tr>
                </thead>
                <tbody>
                    {move || {
                        listed(system)
                            .into_iter()
                            .map(|p| {
                                let pid = p.pid;
                                let is_armed = move || armed.get() == Some(pid);
                                view! {
                                    <tr>
                                        <td class="name">{p.name}</td>
                                        <td class="num">{share(p.cpu)}</td>
                                        <td class="num">{mb(p.memory)}</td>
                                        {(!system).then(|| view! {
                                            <td class="actions">
                                                <button on:click=move |_| stop(pid, false)>{t("Kapat", "Quit")}</button>
                                                <button
                                                    class="danger"
                                                    class:armed=is_armed
                                                    title=t("Yanıt vermiyorsa: kaydedilmemiş işler gider", "If it does not respond: unsaved work is lost")
                                                    on:click=move |_| if is_armed() { stop(pid, true) } else { armed.set(Some(pid)) }
                                                >
                                                    {move || if is_armed() { t("Emin misin?", "Sure?") } else { t("Zorla kapat", "Force quit") }}
                                                </button>
                                            </td>
                                        })}
                                    </tr>
                                }
                            })
                            .collect_view()
                    }}
                </tbody>
            </table>
        }
    };

    view! {
        <main class="page wide">
            <h1>{t("Görev yöneticisi", "Task manager")}</h1>
            {move || match overview.get() {
                None => loading().into_any(),
                Some(o) => view! {
                    <section class="meters">
                        {meter("cpu", t("İşlemci", "CPU"), o.cpu, String::new())}
                        {meter(
                            "activity",
                            t("Bellek", "Memory"),
                            o.memory.used as f64 / o.memory.total.max(1) as f64,
                            format!("{} / {}", gb(o.memory.used), gb(o.memory.total)),
                        )}
                        {meter(
                            "disk",
                            t("Disk", "Disk"),
                            o.disk.used as f64 / o.disk.total.max(1) as f64,
                            format!("{} / {}", gb(o.disk.used), gb(o.disk.total)),
                        )}
                    </section>
                }
                .into_any(),
            }}
            <div class="toolbar">
                <label class="search">
                    {icon("search")}
                    <input type="search" placeholder=t("Program ara", "Find a program") bind:value=query />
                </label>
            </div>
            <section class="card flush">{table(false)}</section>
            <p class="hint">
                {t(
                    "Firefox'un sekmeleri tek satırda: bir sekme yavaşsa Firefox'un kendi görev yöneticisine bak (Shift+Esc).",
                    "Firefox's tabs are one row: if a tab is slow, see Firefox's own task manager (Shift+Esc).",
                )}
            </p>
            <h2 class="group">
                <button class="ghost" aria-expanded=move || show_system.get().to_string() on:click=move |_| show_system.update(|s| *s = !*s)>
                    {move || if show_system.get() { icon("chevron-down").into_any() } else { icon("chevron-right").into_any() }}
                    {t("Sistem", "System")}
                </button>
            </h2>
            <Show when=move || show_system.get()>
                <p class="hint">{t("Bunlar Karakulak'ın çalışması için gerekli, kapatılamaz.", "Karakulak needs these to run; they cannot be quit.")}</p>
                <section class="card flush">{table(true)}</section>
            </Show>
            <Toasts error set_error />
        </main>
    }
}

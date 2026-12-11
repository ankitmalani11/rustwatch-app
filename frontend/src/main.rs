use gloo_net::http::Request;
use leptos::prelude::*;
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

//const API: &str = "http://172.16.10.75:8080";
const API: &str = "";

#[derive(Clone, Debug, Deserialize)]
struct Service {
    id: i64,
    name: String,
    url: String,
    status: String,
    last_response_ms: Option<i64>,
}

#[derive(Deserialize)]
struct Version {
    app: String,
    version: String,
}

async fn fetch_services() -> Result<Vec<Service>, String> {
    let response = Request::get(&format!("{}/api/services", API))
        .send()
        .await
        .map_err(|e| e.to_string())?;

    if !response.ok() {
        return Err(format!("API error: {}", response.status()));
    }

    response
        .json::<Vec<Service>>()
        .await
        .map_err(|e| e.to_string())
}

fn refresh_services(set_services: WriteSignal<Vec<Service>>, set_error: WriteSignal<String>) {
    spawn_local(async move {
        match fetch_services().await {
            Ok(data) => {
                set_services.set(data);
                set_error.set(String::new());
            }
            Err(err) => set_error.set(err),
        }
    });
}

#[component]
fn App() -> impl IntoView {
    let (services, set_services) = signal(Vec::<Service>::new());

    let (name, set_name) = signal(String::new());
    let (url, set_url) = signal(String::new());

    let (version, set_version) = signal("Loading...".to_string());
    let (error, set_error) = signal(String::new());
    let (message, set_message) = signal(String::new());

    // Load initial data.
    refresh_services(set_services, set_error);

    spawn_local(async move {
        let result = Request::get(&format!("{}/api/version", API)).send().await;

        if let Ok(response) = result {
            if let Ok(data) = response.json::<Version>().await {
                set_version.set(format!("{} v{}", data.app, data.version));
            }
        }
    });

    let add_service = move |_| {
        let service_name = name.get();
        let service_url = url.get();

        if service_name.trim().is_empty() || service_url.trim().is_empty() {
            set_error.set("Name and URL are required".to_string());
            return;
        }

        spawn_local(async move {
            let body = serde_json::json!({
                "name": service_name,
                "url": service_url
            });

            let result = Request::post(&format!("{}/api/services", API))
                .header("Content-Type", "application/json")
                .json(&body);

            match result {
                Ok(request) => match request.send().await {
                    Ok(response) if response.ok() => {
                        set_name.set(String::new());
                        set_url.set(String::new());

                        set_message.set("Service added successfully".to_string());

                        refresh_services(set_services, set_error);
                    }

                    Ok(response) => {
                        set_error.set(format!("Unable to add service: HTTP {}", response.status()));
                    }

                    Err(err) => {
                        set_error.set(err.to_string());
                    }
                },

                Err(err) => {
                    set_error.set(err.to_string());
                }
            }
        });
    };

    view! {
        <main class="container">

            <header class="header">
                <div>
                    <h1>"RustWatch"</h1>
                    <p>"Lightweight Infrastructure Monitoring"</p>
                </div>

                <div class="version">
                    {move || version.get()}
                </div>
            </header>

            <section class="stats">
                <div class="stat-card">
                    <span>"Total Services"</span>
                    <h2>
                        {move || services.get().len()}
                    </h2>
                </div>

                <div class="stat-card">
                    <span>"Healthy"</span>
                    <h2 class="green">
                        {move || services.get()
                            .iter()
                            .filter(|s| s.status == "UP")
                            .count()}
                    </h2>
                </div>

                <div class="stat-card">
                    <span>"Unhealthy"</span>
                    <h2 class="red">
                        {move || services.get()
                            .iter()
                            .filter(|s| s.status == "DOWN")
                            .count()}
                    </h2>
                </div>
            </section>

            <section class="panel">
                <h2>"Add Monitoring Target"</h2>

                <div class="form">
                    <input
                        type="text"
                        placeholder="Service name"
                        prop:value=move || name.get()
                        on:input=move |ev| {
                            set_name.set(event_target_value(&ev));
                        }
                    />

                    <input
                        type="url"
                        placeholder="https://example.com"
                        prop:value=move || url.get()
                        on:input=move |ev| {
                            set_url.set(event_target_value(&ev));
                        }
                    />

                    <button on:click=add_service>
                        "Add Service"
                    </button>
                </div>

                <p class="success">
                    {move || message.get()}
                </p>

                <p class="error">
                    {move || error.get()}
                </p>
            </section>

            <section class="panel">
                <div class="section-heading">
                    <h2>"Monitored Services"</h2>

                    <button
                        class="refresh"
                        on:click=move |_| {
                            refresh_services(
                                set_services,
                                set_error
                            );
                        }
                    >
                        "Refresh"
                    </button>
                </div>

                <div class="table-wrapper">
                    <table>
                        <thead>
                            <tr>
                                <th>"ID"</th>
                                <th>"Service"</th>
                                <th>"URL"</th>
                                <th>"Status"</th>
                                <th>"Response Time"</th>
                            </tr>
                        </thead>

                        <tbody>
                            {move || services.get()
                                .into_iter()
                                .map(|service| {
                                    let status = service.status.clone();

                                    view! {
                                        <tr>
                                            <td>{service.id}</td>

                                            <td>{service.name}</td>

                                            <td>{service.url}</td>

                                            <td>
                                                <span class={
                                                    if status == "UP" {
                                                        "status up"
                                                    } else if status == "DOWN" {
                                                        "status down"
                                                    } else {
                                                        "status unknown"
                                                    }
                                                }>
                                                    {status.clone()}
                                                </span>
                                            </td>

                                            <td>
                                                {service.last_response_ms
                                                    .map(|v| format!("{} ms", v))
                                                    .unwrap_or_else(
                                                        || "-".to_string()
                                                    )}
                                            </td>
                                        </tr>
                                    }
                                })
                                .collect_view()
                            }
                        </tbody>
                    </table>
                </div>

            </section>

            <footer>
                "RustWatch v1.1.0 | Built with Rust + Leptos + Axum"
            </footer>

        </main>
    }
}

fn main() {
    mount_to_body(|| {
        view! {
            <App />
        }
    });
}

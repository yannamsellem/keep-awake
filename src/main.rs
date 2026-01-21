mod application;
mod domain;
mod infrastructure;

use application::KeepAwakeService;
use domain::{WakeDuration, WakeMode};
use infrastructure::CaffeinateController;

use iced::widget::{button, column, container, text};
use iced::{Alignment, Element, Length, Task, Theme};
use std::sync::Arc;
use tokio::sync::Mutex;

struct KeepAwakeApp {
    service: Arc<Mutex<KeepAwakeService<CaffeinateController>>>,

    is_running: bool,
    status_text: String,
}

#[derive(Debug, Clone)]
enum Message {
    ToggleClicked,
    SessionToggled(Result<String, String>),
}

impl KeepAwakeApp {
    async fn toggle_service(
        service: Arc<Mutex<KeepAwakeService<CaffeinateController>>>,
        should_stop: bool,
    ) -> Result<String, String> {
        let mut svc = service.lock().await;

        if should_stop {
            svc.stop_current_session()
                .await
                .map(|_| "Stopped".to_string())
                .map_err(|e| e.to_string())
        } else {
            svc.start_session(WakeMode::Display, WakeDuration::Indefinite)
                .await
                .map(|id| format!("Running (ID: {})", id))
                .map_err(|e| e.to_string())
        }
    }

    fn new() -> (Self, Task<Message>) {
        let controller = CaffeinateController::new();
        let service = KeepAwakeService::new(controller);

        (
            Self {
                service: Arc::new(Mutex::new(service)),
                is_running: false,
                status_text: "Ready".to_string(),
            },
            Task::none(),
        )
    }

    fn title(&self) -> String {
        String::from("Keep Awake")
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::ToggleClicked => {
                // UI is updated optimistically or we wait? Let's wait for result.
                self.status_text = "Working...".to_string();

                // Prepare the async work
                let service = self.service.clone();
                let stopping = self.is_running;

                // Create a Command (Task) to perform the work
                Task::perform(
                    KeepAwakeApp::toggle_service(service, stopping),
                    Message::SessionToggled,
                )
            }
            Message::SessionToggled(result) => {
                match result {
                    Ok(msg) => {
                        self.is_running = !self.is_running;
                        self.status_text = msg;
                    }
                    Err(err) => {
                        self.status_text = format!("Error: {}", err);
                    }
                }
                Task::none()
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let status = text(&self.status_text).size(20);

        let toggle_btn = button(if self.is_running {
            "STOP 🛑"
        } else {
            "ACTIVATE ☕️"
        })
        .padding(15)
        .on_press(Message::ToggleClicked);

        let content = column![status, toggle_btn]
            .spacing(20)
            .align_x(Alignment::Center);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .into()
    }
}

fn main() -> iced::Result {
    iced::application(KeepAwakeApp::new, KeepAwakeApp::update, KeepAwakeApp::view)
        .theme(Theme::Dark)
        .title(KeepAwakeApp::title)
        .run()
}

use password_tracker::*;
use iced::alignment::Horizontal;
use iced::text_input::TextInput;
use iced::button::Button;
use iced::{Application, Column, Command, Element, Length, Row, Text, Container};
use std::collections::HashMap;

#[derive(Debug, Default)]
struct State {
    // メイン画面の状態
    current_view: View,
    // 入力フィールドの値
    title_value: String,
    username_value: String,
    password_value: String,
    url_value: String,
    notes_value: String,
    category_value: String,
    // パスワード生成オプション
    password_length_value: String,
    include_uppercase: bool,
    include_lowercase: bool,
    include_numbers: bool,
    include_symbols: bool,
    exclude_similar: bool,
    // メッセージ
    message: String,
    message_color: [f32; 3],
    // 選択されたエントリ
    selected_entry_id: Option<String>,
    // entry_button_statesは廃止
}

#[derive(Debug, Clone, PartialEq)]
enum View {
    Main,
    AddEntry,
    EditEntry(String),
    PasswordGenerator,
}

impl Default for View {
    fn default() -> Self {
        View::Main
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    // ナビゲーション
    ShowMain,
    ShowAddEntry,
    ShowEditEntry(String),
    ShowPasswordGenerator,
    
    // 入力フィールド
    TitleChanged(String),
    UsernameChanged(String),
    PasswordChanged(String),
    UrlChanged(String),
    NotesChanged(String),
    CategoryChanged(String),
    SearchChanged(String),
    PasswordLengthChanged(String),
    
    // パスワード生成オプション
    ToggleUppercase,
    ToggleLowercase,
    ToggleNumbers,
    ToggleSymbols,
    ToggleExcludeSimilar,
    
    // アクション
    AddEntry,
    UpdateEntry,
    DeleteEntry(String),
    GeneratePassword,
    CopyPassword(String),
    CopyUsername(String),
    
    // その他
    ClearMessage,
}

#[derive(Default)]
pub struct PasswordTrackerApp {
    tracker: PasswordTracker,
    state: State,
    // UI部品のStateをすべてこちらに移動
    // テキスト入力
    title_input: iced::text_input::State,
    username_input: iced::text_input::State,
    password_input: iced::text_input::State,
    url_input: iced::text_input::State,
    notes_input: iced::text_input::State,
    category_input: iced::text_input::State,
    password_length: iced::text_input::State,
    search_input: iced::text_input::State,
    // ボタン
    add_button: iced::button::State,
    generator_button: iced::button::State,
    add_entry_button: iced::button::State,
    cancel_button: iced::button::State,
    update_button: iced::button::State,
    generate_button: iced::button::State,
    back_button: iced::button::State,
    // 検索値
    search_value: String,
}

impl PasswordTrackerApp {
    fn clear_input_fields(&mut self) {
        self.state.title_value.clear();
        self.state.username_value.clear();
        self.state.password_value.clear();
        self.state.url_value.clear();
        self.state.notes_value.clear();
        self.state.category_value.clear();
    }
    
    fn show_message(&mut self, message: String, color: [f32; 3]) {
        self.state.message = message;
        self.state.message_color = color;
    }
    
    fn load_entry_for_edit(&mut self, entry_id: &str) {
        if let Some(entry) = self.tracker.get_entry(entry_id) {
            self.state.title_value = entry.title.clone();
            self.state.username_value = entry.username.clone();
            self.state.password_value = entry.password.clone();
            self.state.url_value = entry.url.clone().unwrap_or_default();
            self.state.notes_value = entry.notes.clone().unwrap_or_default();
            self.state.category_value = entry.category.clone();
            self.state.selected_entry_id = Some(entry_id.to_string());
        }
    }
}

impl Application for PasswordTrackerApp {
    type Executor = iced::executor::Default;
    type Message = Message;
    type Flags = ();

    fn new(_flags: ()) -> (PasswordTrackerApp, Command<Self::Message>) {
        (PasswordTrackerApp::default(), Command::none())
    }

    fn title(&self) -> String {
        "パスワードトラッカー".to_string()
    }

    fn update(&mut self, message: Self::Message) -> Command<Self::Message> {
        match message {
            Message::ShowMain => {
                self.state.current_view = View::Main;
                self.clear_input_fields();
            }
            Message::ShowAddEntry => {
                self.state.current_view = View::AddEntry;
                self.clear_input_fields();
                self.state.selected_entry_id = None;
            }
            Message::ShowEditEntry(entry_id) => {
                self.state.current_view = View::EditEntry(entry_id.clone());
                self.load_entry_for_edit(&entry_id);
            }
            Message::ShowPasswordGenerator => {
                self.state.current_view = View::PasswordGenerator;
                self.state.password_length_value = "16".to_string();
                self.state.include_uppercase = true;
                self.state.include_lowercase = true;
                self.state.include_numbers = true;
                self.state.include_symbols = true;
                self.state.exclude_similar = true;
            }
            
            // 入力フィールドの更新
            Message::TitleChanged(value) => self.state.title_value = value,
            Message::UsernameChanged(value) => self.state.username_value = value,
            Message::PasswordChanged(value) => self.state.password_value = value,
            Message::UrlChanged(value) => self.state.url_value = value,
            Message::NotesChanged(value) => self.state.notes_value = value,
            Message::CategoryChanged(value) => self.state.category_value = value,
            Message::SearchChanged(value) => self.search_value = value,
            Message::PasswordLengthChanged(value) => self.state.password_length_value = value,
            
            // パスワード生成オプション
            Message::ToggleUppercase => self.state.include_uppercase = !self.state.include_uppercase,
            Message::ToggleLowercase => self.state.include_lowercase = !self.state.include_lowercase,
            Message::ToggleNumbers => self.state.include_numbers = !self.state.include_numbers,
            Message::ToggleSymbols => self.state.include_symbols = !self.state.include_symbols,
            Message::ToggleExcludeSimilar => self.state.exclude_similar = !self.state.exclude_similar,
            
            // アクション
            Message::AddEntry => {
                if self.state.title_value.is_empty() || self.state.username_value.is_empty() || self.state.password_value.is_empty() {
                    self.show_message("タイトル、ユーザー名、パスワードは必須です".to_string(), [1.0, 0.0, 0.0]);
                    return Command::none();
                }
                
                let mut entry = PasswordEntry::new(
                    self.state.title_value.clone(),
                    self.state.username_value.clone(),
                    self.state.password_value.clone(),
                    if self.state.category_value.is_empty() { "その他".to_string() } else { self.state.category_value.clone() }
                );
                
                if !self.state.url_value.is_empty() {
                    entry = entry.with_url(self.state.url_value.clone());
                }
                
                if !self.state.notes_value.is_empty() {
                    entry = entry.with_notes(self.state.notes_value.clone());
                }
                
                self.tracker.add_entry(entry);
                self.show_message("エントリが追加されました".to_string(), [0.0, 1.0, 0.0]);
                self.state.current_view = View::Main;
                self.clear_input_fields();
            }
            
            Message::UpdateEntry => {
                if let Some(entry_id) = &self.state.selected_entry_id {
                    if let Some(entry) = self.tracker.get_entry(entry_id) {
                        let mut updated_entry = entry.clone();
                        updated_entry.title = self.state.title_value.clone();
                        updated_entry.username = self.state.username_value.clone();
                        updated_entry.password = self.state.password_value.clone();
                        updated_entry.category = if self.state.category_value.is_empty() { "その他".to_string() } else { self.state.category_value.clone() };
                        
                        if !self.state.url_value.is_empty() {
                            updated_entry.url = Some(self.state.url_value.clone());
                        } else {
                            updated_entry.url = None;
                        }
                        
                        if !self.state.notes_value.is_empty() {
                            updated_entry.notes = Some(self.state.notes_value.clone());
                        } else {
                            updated_entry.notes = None;
                        }
                        
                        if self.tracker.update_entry(entry_id, updated_entry) {
                            self.show_message("エントリが更新されました".to_string(), [0.0, 1.0, 0.0]);
                            self.state.current_view = View::Main;
                            self.clear_input_fields();
                        }
                    }
                }
            }
            
            Message::DeleteEntry(entry_id) => {
                if self.tracker.remove_entry(&entry_id) {
                    self.show_message("エントリが削除されました".to_string(), [0.0, 1.0, 0.0]);
                }
            }
            
            Message::GeneratePassword => {
                let length: usize = self.state.password_length_value.parse().unwrap_or(16);
                let options = PasswordGeneratorOptions {
                    length,
                    include_uppercase: self.state.include_uppercase,
                    include_lowercase: self.state.include_lowercase,
                    include_numbers: self.state.include_numbers,
                    include_symbols: self.state.include_symbols,
                    exclude_similar: self.state.exclude_similar,
                };
                
                let generated_password = PasswordTracker::generate_password(&options);
                self.state.password_value = generated_password;
                self.show_message("パスワードが生成されました".to_string(), [0.0, 1.0, 0.0]);
            }
            
            Message::CopyPassword(_password) => {
                self.show_message("パスワードをコピーしました".to_string(), [0.0, 1.0, 0.0]);
            }
            
            Message::CopyUsername(_username) => {
                self.show_message("ユーザー名をコピーしました".to_string(), [0.0, 1.0, 0.0]);
            }
            
            Message::ClearMessage => {
                self.state.message.clear();
            }
        };
        Command::none()
    }

    fn view(&mut self) -> Element<Self::Message> {
        match self.state.current_view {
            View::Main => self.view_main(),
            View::AddEntry => self.view_add_entry(),
            View::EditEntry(_) => self.view_edit_entry(),
            View::PasswordGenerator => self.view_password_generator(),
        }
    }
}

impl PasswordTrackerApp {
    fn view_main(&mut self) -> Element<Message> {
        let title = Text::new("パスワードトラッカー")
            .width(Length::Fill)
            .size(40)
            .color([0.2, 0.2, 0.2])
            .horizontal_alignment(Horizontal::Center);

        let message = if !self.state.message.is_empty() {
            Text::new(&self.state.message)
                .width(Length::Fill)
                .size(16)
                .color(self.state.message_color)
                .horizontal_alignment(Horizontal::Center)
        } else {
            Text::new("")
        };

        // entriesの取得を先に行う
        let entries = if self.search_value.is_empty() {
            self.tracker.get_all_entries()
        } else {
            self.tracker.search_entries(&self.search_value)
        };

        let mut entries_column = Column::new().spacing(10);
        for (id, entry) in entries {
            let strength = PasswordTracker::evaluate_password_strength(&entry.password);
            let strength_text = Text::new(format!("強度: {}", strength.to_string()))
                .size(14)
                .color(strength.color());

            let title_text = Text::new(&entry.title)
                .size(18)
                .color([0.2, 0.2, 0.2]);

            let username_text = Text::new(&entry.username)
                .size(14)
                .color([0.4, 0.4, 0.4]);

            let category_text = Text::new(&entry.category)
                .size(12)
                .color([0.6, 0.6, 0.6]);

            let entry_content = Column::new()
                .spacing(5)
                .push(title_text)
                .push(username_text)
                .push(category_text)
                .push(strength_text);

            entries_column = entries_column.push(
                Container::new(entry_content)
                    .padding(15)
            );
        }
        let entries_list: Element<_> = entries_column.into();

        let add_button = Button::new(
            &mut self.add_button,
            Text::new("新規追加")
        )
        .on_press(Message::ShowAddEntry)
        .padding(10);

        let generator_button = Button::new(
            &mut self.generator_button,
            Text::new("パスワード生成")
        )
        .on_press(Message::ShowPasswordGenerator)
        .padding(10);

        let button_row = Row::new()
            .spacing(20)
            .push(add_button)
            .push(generator_button);

        // search_inputの借用を独立したブロックで行う
        let search_input_widget = {
            let search_input_state = &mut self.search_input;
            let search_value = &mut self.search_value;
            TextInput::new(
                search_input_state,
                "検索...",
                search_value,
                Message::SearchChanged,
            )
            .padding(10)
            .size(20)
        };

        let content = Column::new()
            .padding(20)
            .max_width(800)
            .spacing(20)
            .push(title)
            .push(message)
            .push(search_input_widget)
            .push(button_row)
            .push(entries_list);

        Container::new(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn view_add_entry(&mut self) -> Element<Message> {
        let title = Text::new("新規エントリ追加")
            .width(Length::Fill)
            .size(30)
            .color([0.2, 0.2, 0.2])
            .horizontal_alignment(Horizontal::Center);

        let title_input = TextInput::new(
            &mut self.title_input,
            "タイトル",
            &mut self.state.title_value,
            Message::TitleChanged,
        )
        .padding(10)
        .size(20);

        let username_input = TextInput::new(
            &mut self.username_input,
            "ユーザー名",
            &mut self.state.username_value,
            Message::UsernameChanged,
        )
        .padding(10)
        .size(20);

        let password_input = TextInput::new(
            &mut self.password_input,
            "パスワード",
            &mut self.state.password_value,
            Message::PasswordChanged,
        )
        .padding(10)
        .size(20);

        let url_input = TextInput::new(
            &mut self.url_input,
            "URL（オプション）",
            &mut self.state.url_value,
            Message::UrlChanged,
        )
        .padding(10)
        .size(20);

        let category_input = TextInput::new(
            &mut self.category_input,
            "カテゴリ",
            &mut self.state.category_value,
            Message::CategoryChanged,
        )
        .padding(10)
        .size(20);

        let notes_input = TextInput::new(
            &mut self.notes_input,
            "メモ（オプション）",
            &mut self.state.notes_value,
            Message::NotesChanged,
        )
        .padding(10)
        .size(20);

        let add_button = Button::new(
            &mut self.add_entry_button,
            Text::new("追加")
        )
        .on_press(Message::AddEntry)
        .padding(10);

        let cancel_button = Button::new(
            &mut self.cancel_button,
            Text::new("キャンセル")
        )
        .on_press(Message::ShowMain)
        .padding(10);

        let button_row = Row::new()
            .spacing(20)
            .push(add_button)
            .push(cancel_button);

        let content = Column::new()
            .padding(20)
            .max_width(600)
            .spacing(15)
            .push(title)
            .push(title_input)
            .push(username_input)
            .push(password_input)
            .push(url_input)
            .push(category_input)
            .push(notes_input)
            .push(button_row);

        Container::new(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn view_edit_entry(&mut self) -> Element<Message> {
        let title = Text::new("エントリ編集")
            .width(Length::Fill)
            .size(30)
            .color([0.2, 0.2, 0.2])
            .horizontal_alignment(Horizontal::Center);

        let title_input = TextInput::new(
            &mut self.title_input,
            "タイトル",
            &mut self.state.title_value,
            Message::TitleChanged,
        )
        .padding(10)
        .size(20);

        let username_input = TextInput::new(
            &mut self.username_input,
            "ユーザー名",
            &mut self.state.username_value,
            Message::UsernameChanged,
        )
        .padding(10)
        .size(20);

        let password_input = TextInput::new(
            &mut self.password_input,
            "パスワード",
            &mut self.state.password_value,
            Message::PasswordChanged,
        )
        .padding(10)
        .size(20);

        let url_input = TextInput::new(
            &mut self.url_input,
            "URL（オプション）",
            &mut self.state.url_value,
            Message::UrlChanged,
        )
        .padding(10)
        .size(20);

        let category_input = TextInput::new(
            &mut self.category_input,
            "カテゴリ",
            &mut self.state.category_value,
            Message::CategoryChanged,
        )
        .padding(10)
        .size(20);

        let notes_input = TextInput::new(
            &mut self.notes_input,
            "メモ（オプション）",
            &mut self.state.notes_value,
            Message::NotesChanged,
        )
        .padding(10)
        .size(20);

        let update_button = Button::new(
            &mut self.update_button,
            Text::new("更新")
        )
        .on_press(Message::UpdateEntry)
        .padding(10);

        let cancel_button = Button::new(
            &mut self.cancel_button,
            Text::new("キャンセル")
        )
        .on_press(Message::ShowMain)
        .padding(10);

        let button_row = Row::new()
            .spacing(20)
            .push(update_button)
            .push(cancel_button);

        let content = Column::new()
            .padding(20)
            .max_width(600)
            .spacing(15)
            .push(title)
            .push(title_input)
            .push(username_input)
            .push(password_input)
            .push(url_input)
            .push(category_input)
            .push(notes_input)
            .push(button_row);

        Container::new(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    fn view_password_generator(&mut self) -> Element<Message> {
        let title = Text::new("パスワード生成")
            .width(Length::Fill)
            .size(30)
            .color([0.2, 0.2, 0.2])
            .horizontal_alignment(Horizontal::Center);

        let length_input = TextInput::new(
            &mut self.password_length,
            "長さ",
            &mut self.state.password_length_value,
            Message::PasswordLengthChanged,
        )
        .padding(10)
        .size(20);

        let generated_password = Text::new(&self.state.password_value)
            .size(18)
            .color([0.2, 0.2, 0.2]);

        let generate_button = Button::new(
            &mut self.generate_button,
            Text::new("生成")
        )
        .on_press(Message::GeneratePassword)
        .padding(10);

        let back_button = Button::new(
            &mut self.back_button,
            Text::new("戻る")
        )
        .on_press(Message::ShowMain)
        .padding(10);

        let button_row = Row::new()
            .spacing(20)
            .push(generate_button)
            .push(back_button);

        let content = Column::new()
            .padding(20)
            .max_width(600)
            .spacing(15)
            .push(title)
            .push(length_input)
            .push(generated_password)
            .push(button_row);

        Container::new(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}

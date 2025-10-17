use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;
use chrono::{DateTime, Utc};

// パスワードエントリの構造体
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PasswordEntry {
    pub id: String,
    pub title: String,
    pub username: String,
    pub password: String,
    pub url: Option<String>,
    pub notes: Option<String>,
    pub category: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl PasswordEntry {
    pub fn new(title: String, username: String, password: String, category: String) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4().to_string(),
            title,
            username,
            password,
            url: None,
            notes: None,
            category,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn with_url(mut self, url: String) -> Self {
        self.url = Some(url);
        self
    }

    pub fn with_notes(mut self, notes: String) -> Self {
        self.notes = Some(notes);
        self
    }

    pub fn update_password(&mut self, new_password: String) {
        self.password = new_password;
        self.updated_at = Utc::now();
    }
}

// パスワード強度の評価結果
#[derive(Debug, Clone, PartialEq)]
pub enum PasswordStrength {
    VeryWeak,
    Weak,
    Medium,
    Strong,
    VeryStrong,
}

impl PasswordStrength {
    pub fn to_string(&self) -> &'static str {
        match self {
            PasswordStrength::VeryWeak => "非常に弱い",
            PasswordStrength::Weak => "弱い",
            PasswordStrength::Medium => "普通",
            PasswordStrength::Strong => "強い",
            PasswordStrength::VeryStrong => "非常に強い",
        }
    }

    pub fn color(&self) -> [f32; 3] {
        match self {
            PasswordStrength::VeryWeak => [1.0, 0.0, 0.0], // 赤
            PasswordStrength::Weak => [1.0, 0.5, 0.0],     // オレンジ
            PasswordStrength::Medium => [1.0, 1.0, 0.0],   // 黄
            PasswordStrength::Strong => [0.0, 1.0, 0.0],   // 緑
            PasswordStrength::VeryStrong => [0.0, 0.5, 0.0], // 濃い緑
        }
    }
}

// パスワード生成オプション
#[derive(Debug, Clone)]
pub struct PasswordGeneratorOptions {
    pub length: usize,
    pub include_uppercase: bool,
    pub include_lowercase: bool,
    pub include_numbers: bool,
    pub include_symbols: bool,
    pub exclude_similar: bool,
}

impl Default for PasswordGeneratorOptions {
    fn default() -> Self {
        Self {
            length: 16,
            include_uppercase: true,
            include_lowercase: true,
            include_numbers: true,
            include_symbols: true,
            exclude_similar: true,
        }
    }
}

// パスワードトラッカーのメイン構造体
#[derive(Debug, Clone)]
pub struct PasswordTracker {
    entries: HashMap<String, PasswordEntry>,
    categories: Vec<String>,
}

impl Default for PasswordTracker {
    fn default() -> Self {
        let categories = vec![
            "ウェブサイト".to_string(),
            "アプリ".to_string(),
            "銀行".to_string(),
            "仕事".to_string(),
            "個人".to_string(),
        ];
        
        Self {
            entries: HashMap::new(),
            categories,
        }
    }
}

impl PasswordTracker {
    pub fn new() -> Self {
        Self::default()
    }

    // パスワードエントリの追加
    pub fn add_entry(&mut self, entry: PasswordEntry) {
        self.entries.insert(entry.id.clone(), entry);
    }

    // パスワードエントリの取得
    pub fn get_entry(&self, id: &str) -> Option<&PasswordEntry> {
        self.entries.get(id)
    }

    // パスワードエントリの更新
    pub fn update_entry(&mut self, id: &str, entry: PasswordEntry) -> bool {
        if self.entries.contains_key(id) {
            self.entries.insert(id.to_string(), entry);
            true
        } else {
            false
        }
    }

    // パスワードエントリの削除
    pub fn remove_entry(&mut self, id: &str) -> bool {
        self.entries.remove(id).is_some()
    }

    // 全エントリの取得
    pub fn get_all_entries(&self) -> Vec<(String, PasswordEntry)> {
        self.entries.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
    }

    // カテゴリ別エントリの取得
    pub fn get_entries_by_category(&self, category: &str) -> Vec<&PasswordEntry> {
        self.entries
            .values()
            .filter(|entry| entry.category == category)
            .collect()
    }

    // 検索機能
    pub fn search_entries(&self, query: &str) -> Vec<(String, PasswordEntry)> {
        let query = query.to_lowercase();
        self.entries
            .iter()
            .filter(|(_, entry)| {
                entry.title.to_lowercase().contains(&query)
                    || entry.username.to_lowercase().contains(&query)
                    || entry.category.to_lowercase().contains(&query)
            })
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }

    // カテゴリの追加
    pub fn add_category(&mut self, category: String) {
        if !self.categories.contains(&category) {
            self.categories.push(category);
        }
    }

    // カテゴリの取得
    pub fn get_categories(&self) -> &[String] {
        &self.categories
    }

    // パスワード強度の評価
    pub fn evaluate_password_strength(password: &str) -> PasswordStrength {
        let mut score = 0;
        let mut has_uppercase = false;
        let mut has_lowercase = false;
        let mut has_number = false;
        let mut has_symbol = false;

        for ch in password.chars() {
            if ch.is_uppercase() {
                has_uppercase = true;
                score += 2;
            } else if ch.is_lowercase() {
                has_lowercase = true;
                score += 1;
            } else if ch.is_numeric() {
                has_number = true;
                score += 2;
            } else {
                has_symbol = true;
                score += 3;
            }
        }

        // 長さボーナス
        if password.len() >= 12 {
            score += 5;
        } else if password.len() >= 8 {
            score += 3;
        } else if password.len() >= 6 {
            score += 1;
        }

        // 文字種の多様性ボーナス
        let char_types = [has_uppercase, has_lowercase, has_number, has_symbol]
            .iter()
            .filter(|&&x| x)
            .count();
        score += char_types * 2;

        // 重複文字ペナルティ
        let mut char_counts = HashMap::new();
        for ch in password.chars() {
            *char_counts.entry(ch).or_insert(0) += 1;
        }
        let max_repeat = char_counts.values().max().unwrap_or(&1);
        if *max_repeat > 3 {
            score -= 2;
        }

        match score {
            0..=10 => PasswordStrength::VeryWeak,
            11..=20 => PasswordStrength::Weak,
            21..=30 => PasswordStrength::Medium,
            31..=40 => PasswordStrength::Strong,
            _ => PasswordStrength::VeryStrong,
        }
    }

    // パスワード生成
    pub fn generate_password(options: &PasswordGeneratorOptions) -> String {
        let mut chars = Vec::new();
        let mut rng = rand::thread_rng();

        // 使用する文字セットの構築
        if options.include_lowercase {
            chars.extend('a'..='z');
        }
        if options.include_uppercase {
            chars.extend('A'..='Z');
        }
        if options.include_numbers {
            chars.extend('0'..='9');
        }
        if options.include_symbols {
            chars.extend("!@#$%^&*()_+-=[]{}|;:,.<>?".chars());
        }

        if chars.is_empty() {
            return String::new();
        }

        // 類似文字の除外
        if options.exclude_similar {
            chars.retain(|&c| !"l1IO0".contains(c));
        }

        let mut password = String::new();
        for _ in 0..options.length {
            let random_char = chars[rng.gen_range(0..chars.len())];
            password.push(random_char);
        }

        password
    }

    // データの保存（JSON形式）
    pub fn save_to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(&self.entries)
    }

    // データの読み込み（JSON形式）
    pub fn load_from_json(&mut self, json: &str) -> Result<(), serde_json::Error> {
        let entries: HashMap<String, PasswordEntry> = serde_json::from_str(json)?;
        self.entries = entries;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_password_strength_evaluation() {
        assert_eq!(
            PasswordTracker::evaluate_password_strength("123"),
            PasswordStrength::VeryWeak
        );
        assert_eq!(
            PasswordTracker::evaluate_password_strength("password"),
            PasswordStrength::Weak
        );
        assert_eq!(
            PasswordTracker::evaluate_password_strength("Password123"),
            PasswordStrength::Medium
        );
        assert_eq!(
            PasswordTracker::evaluate_password_strength("StrongP@ssw0rd!"),
            PasswordStrength::Strong
        );
    }

    #[test]
    fn test_password_generation() {
        let options = PasswordGeneratorOptions::default();
        let password = PasswordTracker::generate_password(&options);
        assert_eq!(password.len(), 16);
        assert!(password.chars().any(|c| c.is_uppercase()));
        assert!(password.chars().any(|c| c.is_lowercase()));
        assert!(password.chars().any(|c| c.is_numeric()));
    }

    #[test]
    fn test_password_tracker_operations() {
        let mut tracker = PasswordTracker::new();
        
        let entry = PasswordEntry::new(
            "テストサイト".to_string(),
            "testuser".to_string(),
            "password123".to_string(),
            "ウェブサイト".to_string(),
        );
        
        tracker.add_entry(entry);
        assert_eq!(tracker.get_all_entries().len(), 1);
        
        let search_results = tracker.search_entries("テスト");
        assert_eq!(search_results.len(), 1);
    }
}

// IMPROVED VERSION - Med Result, Option og ? operator (EFTER forbedring)
// Denne version bruger korrekt fejlhåndtering

use std::collections::HashMap;
use std::fmt;

#[derive(Debug, Clone)]
pub struct Song {
    pub title: String,
    pub artist: String,
}

#[derive(Debug)]
pub struct Playlist {
    pub name: String,
    pub songs: Vec<Song>,
}

#[derive(Debug, Clone)]
pub enum MusicError {
    PlaylistAlreadyExists(String),
    PlaylistNotFound(String),
    SongAlreadyInPlaylist(String),
    SongNotFound(String),
    EmptyPlaylist(String),
    NoInternetConnection,
    InvalidUser(String),
    AuthenticationFailed,
}

impl fmt::Display for MusicError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            MusicError::PlaylistAlreadyExists(name) => 
                write!(f, "Afspilningslisten '{}' findes allerede!", name),
            MusicError::PlaylistNotFound(name) => 
                write!(f, "Afspilningslisten '{}' blev ikke fundet!", name),
            MusicError::SongAlreadyInPlaylist(title) => 
                write!(f, "Sangen '{}' findes allerede på listen!", title),
            MusicError::SongNotFound(title) => 
                write!(f, "Sangen '{}' blev ikke fundet!", title),
            MusicError::EmptyPlaylist(name) => 
                write!(f, "Afspilningslisten '{}' er tom!", name),
            MusicError::NoInternetConnection => 
                write!(f, "Internetforbindelsen er nede. Prøv igen senere."),
            MusicError::InvalidUser(username) => 
                write!(f, "Brugeren '{}' er ugyldig!", username),
            MusicError::AuthenticationFailed => 
                write!(f, "Login fejlede. Tjek brugernavn og adgangskode."),
        }
    }
}

impl std::error::Error for MusicError {}

pub type Result<T> = std::result::Result<T, MusicError>;

pub struct MusicApp {
    playlists: HashMap<String, Playlist>,
    users: HashMap<String, String>,
    current_user: Option<String>,
}

impl MusicApp {
    pub fn new() -> Self {
        MusicApp {
            playlists: HashMap::new(),
            users: HashMap::new(),
            current_user: None,
        }
    }

    pub fn create_playlist(&mut self, name: &str) -> Result<()> {
        if self.playlists.contains_key(name) {
            return Err(MusicError::PlaylistAlreadyExists(name.to_string()));
        }
        
        self.playlists.insert(
            name.to_string(),
            Playlist {
                name: name.to_string(),
                songs: Vec::new(),
            },
        );
        
        println!(" Afspilningsliste '{}' oprettet!", name);
        Ok(())
    }

    pub fn add_song(&mut self, playlist_name: &str, song: Song) -> Result<()> {
        let playlist = self.playlists.get_mut(playlist_name)
            .ok_or_else(|| MusicError::PlaylistNotFound(playlist_name.to_string()))?;
        
        if playlist.songs.iter().any(|s| s.title == song.title) {
            return Err(MusicError::SongAlreadyInPlaylist(song.title.clone()));
        }
        
        println!(" Sang '{}' tilføjet til '{}'", song.title, playlist_name);
        playlist.songs.push(song);
        Ok(())
    }

    pub fn play_song(&self, playlist_name: &str, song_title: &str, has_internet: bool) -> Result<()> {
        if !has_internet {
            return Err(MusicError::NoInternetConnection);
        }
        
        let playlist = self.playlists.get(playlist_name)
            .ok_or_else(|| MusicError::PlaylistNotFound(playlist_name.to_string()))?;
        
        let song = playlist.songs.iter()
            .find(|s| s.title == song_title)
            .ok_or_else(|| MusicError::SongNotFound(song_title.to_string()))?;
        
        println!(" Afspiller: {} af {}", song.title, song.artist);
        Ok(())
    }

    pub fn get_first_song(&self, playlist_name: &str) -> Result<&Song> {
        let playlist = self.playlists.get(playlist_name)
            .ok_or_else(|| MusicError::PlaylistNotFound(playlist_name.to_string()))?;
        
        playlist.songs.first()
            .ok_or_else(|| MusicError::EmptyPlaylist(playlist_name.to_string()))
    }

    pub fn list_songs(&self, playlist_name: &str) -> Result<Vec<&Song>> {
        let playlist = self.playlists.get(playlist_name)
            .ok_or_else(|| MusicError::PlaylistNotFound(playlist_name.to_string()))?;
        
        Ok(playlist.songs.iter().collect())
    }

    pub fn register_user(&mut self, username: &str, password: &str) -> Result<()> {
        if self.users.contains_key(username) {
            return Err(MusicError::InvalidUser(format!("Brugernavn '{}' er allerede taget", username)));
        }
        
        self.users.insert(username.to_string(), password.to_string());
        println!(" Bruger '{}' registreret!", username);
        Ok(())
    }

    pub fn login(&mut self, username: &str, password: &str) -> Result<()> {
        match self.users.get(username) {
            Some(stored_password) if stored_password == password => {
                self.current_user = Some(username.to_string());
                println!(" Bruger '{}' logget ind!", username);
                Ok(())
            }
            Some(_) => Err(MusicError::AuthenticationFailed),
            None => Err(MusicError::InvalidUser(username.to_string())),
        }
    }

    pub fn simulate_streaming(&self, playlist_name: &str, song_title: &str) -> Result<()> {
        println!("\n Starter streaming af '{}'...", song_title);
        
        self.play_song(playlist_name, song_title, true)?;
        
        for i in 1..=5 {
            let has_connection = i != 3;
            
            if !has_connection {
                println!("Forbindelse afbrudt ved {}%!", i * 20);
                return Err(MusicError::NoInternetConnection);
            }
            
            println!("Streaming: {}% gennemført", i * 20);
            std::thread::sleep(std::time::Duration::from_millis(300));
        }
        
        println!("Streaming gennemført!");
        Ok(())
    }

    pub fn get_current_user(&self) -> Option<&String> {
        self.current_user.as_ref()
    }
}

pub fn run_improved_demo() {
    println!("=== MUSIKSTREAMING APP - IMPROVED VERSION ===\n");
    
    let mut app = MusicApp::new();
    
    println!("Test 1: Opret afspilningsliste");
    match app.create_playlist("Rock Classics") {
        Ok(_) => {},
        Err(e) => println!("Fejl: {}", e),
    }
    
    println!("\nTest 2: Tilføj sange");
    let songs = vec![
        Song {
            title: "Bohemian Rhapsody".to_string(),
            artist: "Queen".to_string(),
        },
        Song {
            title: "Stairway to Heaven".to_string(),
            artist: "Led Zeppelin".to_string(),
        },
        Song {
            title: "Hotel California".to_string(),
            artist: "Eagles".to_string(),
        },
    ];
    
    for song in songs {
        if let Err(e) = app.add_song("Rock Classics", song) {
            println!("Fejl: {}", e);
        }
    }
    
    println!("\nTest 3: Afspil sang (med internet)");
    match app.play_song("Rock Classics", "Bohemian Rhapsody", true) {
        Ok(_) => {},
        Err(e) => println!("Fejl: {}", e),
    }
    
    println!("\nTest 4: Håndter fejl - duplikat afspilningsliste");
    match app.create_playlist("Rock Classics") {
        Ok(_) => {},
        Err(e) => println!("Fejl håndteret: {}", e),
    }
    
    println!("\nTest 5: Håndter fejl - manglende afspilningsliste");
    match app.add_song("Pop Hits", Song {
        title: "Test".to_string(),
        artist: "Test".to_string(),
    }) {
        Ok(_) => {},
        Err(e) => println!("Fejl håndteret: {}", e),
    }
    
    println!("\nTest 6: Håndter fejl - sang findes ikke");
    match app.play_song("Rock Classics", "Unknown Song", true) {
        Ok(_) => {},
        Err(e) => println!("Fejl håndteret: {}", e),
    }
    
    println!("\nTest 7: Håndter fejl - ingen internet");
    match app.play_song("Rock Classics", "Bohemian Rhapsody", false) {
        Ok(_) => {},
        Err(e) => println!("Fejl håndteret: {}", e),
    }
    
    println!("\nTest 8: Håndter fejl - tom afspilningsliste");
    app.create_playlist("Empty List").ok();
    match app.get_first_song("Empty List") {
        Ok(song) => println!("Første sang: {}", song.title),
        Err(e) => println!("Fejl håndteret: {}", e),
    }
    
    println!("\nTest 9: Brugerautentifikation");
    app.register_user("alice", "password123").ok();
    
    match app.login("alice", "forkert_password") {
        Ok(_) => {},
        Err(e) => println!("Fejl håndteret: {}", e),
    }
    
    match app.login("alice", "password123") {
        Ok(_) => {},
        Err(e) => println!("Fejl: {}", e),
    }
    
    println!("\nTest 10: Simuler streaming med afbrydelse");
    match app.simulate_streaming("Rock Classics", "Hotel California") {
        Ok(_) => {},
        Err(e) => println!("Streaming fejlede: {}", e),
    }
    
    println!("\n=== IMPROVED VERSION TESTS GENNEMFØRT ===");
    println!("Bemærk: Alle fejl blev håndteret uden crash! ✓");
}

mod improved;

use std::collections::HashMap;

#[derive(Debug, Clone)]
struct Song {
    title: String,
    artist: String,
}

#[derive(Debug)]
struct Playlist {
    name: String,
    songs: Vec<Song>,
}

struct MusicAppBaseline {
    playlists: HashMap<String, Playlist>,
    users: Vec<String>,
}

impl MusicAppBaseline {
    fn new() -> Self {
        MusicAppBaseline {
            playlists: HashMap::new(),
            users: Vec::new(),
        }
    }

    fn create_playlist_baseline(&mut self, name: &str) {
        if self.playlists.contains_key(name) {
            panic!("Afspilningslisten '{}' findes allerede!", name);
        }
        self.playlists.insert(
            name.to_string(),
            Playlist {
                name: name.to_string(),
                songs: Vec::new(),
            },
        );
        println!("✓ Afspilningsliste '{}' oprettet!", name);
    }

    fn add_song_baseline(&mut self, playlist_name: &str, song: Song) {
        let playlist = self.playlists.get_mut(playlist_name).unwrap();
        
        if playlist.songs.iter().any(|s| s.title == song.title) {
            panic!("Sangen '{}' findes allerede på listen!", song.title);
        }
        
        playlist.songs.push(song.clone());
        println!("✓ Sang '{}' tilføjet til '{}'", song.title, playlist_name);
    }

    fn play_song_baseline(&self, playlist_name: &str, song_title: &str, has_internet: bool) {
        let playlist = self.playlists.get(playlist_name)
            .expect("Afspilningslisten findes ikke!");
        
        let song = playlist.songs.iter()
            .find(|s| s.title == song_title)
            .expect("Sangen findes ikke på listen!");
        
        if !has_internet {
            panic!("Internetforbindelsen er nede. Kan ikke afspille!");
        }
        
        println!("♫ Afspiller: {} af {}", song.title, song.artist);
    }

    fn get_first_song_baseline(&self, playlist_name: &str) -> Song {
        let playlist = self.playlists.get(playlist_name).unwrap();
        playlist.songs[0].clone()
    }
}

fn run_baseline_demo() {
    println!("=== MUSIKSTREAMING APP - BASELINE VERSION ===\n");
    
    let mut app = MusicAppBaseline::new();
    
    println!("Test 1: Opret afspilningsliste");
    app.create_playlist_baseline("Rock Classics");
    
    println!("\nTest 2: Tilføj sange");
    app.add_song_baseline("Rock Classics", Song {
        title: "Bohemian Rhapsody".to_string(),
        artist: "Queen".to_string(),
    });
    
    app.add_song_baseline("Rock Classics", Song {
        title: "Stairway to Heaven".to_string(),
        artist: "Led Zeppelin".to_string(),
    });
    
    println!("\nTest 3: Afspil sang");
    app.play_song_baseline("Rock Classics", "Bohemian Rhapsody", true);
    
    println!("\n=== BASELINE TESTS GENNEMFØRT ===");
    println!("Bemærk: Denne version vil crashe ved fejl!");
    println!("Prøv at uncommente fejl-scenarierne nedenfor for at se panic:\n");
    
    // Dette er til Panic/Crashes, fjern // for at se dem
    // app.create_playlist_baseline("Rock Classics"); // Duplikat!
    // app.add_song_baseline("Pop Hits", Song { title: "Test".to_string(), artist: "Test".to_string() }); // Liste findes ikke!
    // app.play_song_baseline("Rock Classics", "Unknown Song", true); // Sang findes ikke!
    // app.play_song_baseline("Rock Classics", "Bohemian Rhapsody", false); // Ingen internet!
    // let song = app.get_first_song_baseline("Empty List"); // Tom liste!
}

fn main() {
    println!("MUSIKSTREAMING APP - FEJLHÅNDTERING DEMONSTRATION");
    
    println!("Vælg hvilken version du vil køre:");
    println!("1. BASELINE (med panic/unwrap - FØR forbedring)");
    println!("2. IMPROVED (med Result/? - EFTER forbedring)");
    println!("3. Kør begge versioner\n");
    
    let choice = std::env::args().nth(1).unwrap_or_else(|| "2".to_string());
    
    match choice.as_str() {
        "1" => run_baseline_demo(),
        "2" => improved::run_improved_demo(),
        "3" => {
            run_baseline_demo();
            println!("\n\n");
            improved::run_improved_demo();
        }
        _ => {
            println!("Kører IMPROVED version som standard...\n");
            improved::run_improved_demo();
        }
    }

    println!(" Brug: cargo run [1|2|3] for at vælge version");
    println!(" cargo test for at køre alle tests");
}

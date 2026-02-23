use music_app::{MusicApp, Song, MusicError};

#[test]
fn test_create_playlist_success() {
    let mut app = MusicApp::new();
    let result = app.create_playlist("Test Playlist");
    assert!(result.is_ok());
}

#[test]
fn test_create_duplicate_playlist() {
    let mut app = MusicApp::new();
    app.create_playlist("Test Playlist").unwrap();
    let result = app.create_playlist("Test Playlist");
    assert!(result.is_err());
    match result {
        Err(MusicError::PlaylistAlreadyExists(_)) => {},
        _ => panic!("Expected PlaylistAlreadyExists error"),
    }
}

#[test]
fn test_add_song_success() {
    let mut app = MusicApp::new();
    app.create_playlist("Rock").unwrap();
    let result = app.add_song("Rock", Song {
        title: "Test Song".to_string(),
        artist: "Test Artist".to_string(),
    });
    assert!(result.is_ok());
}

#[test]
fn test_add_song_to_nonexistent_playlist() {
    let mut app = MusicApp::new();
    let result = app.add_song("Nonexistent", Song {
        title: "Test".to_string(),
        artist: "Test".to_string(),
    });
    assert!(result.is_err());
    match result {
        Err(MusicError::PlaylistNotFound(_)) => {},
        _ => panic!("Expected PlaylistNotFound error"),
    }
}

#[test]
fn test_add_duplicate_song() {
    let mut app = MusicApp::new();
    app.create_playlist("Rock").unwrap();
    let song = Song {
        title: "Test Song".to_string(),
        artist: "Test Artist".to_string(),
    };
    app.add_song("Rock", song.clone()).unwrap();
    let result = app.add_song("Rock", song);
    assert!(result.is_err());
    match result {
        Err(MusicError::SongAlreadyInPlaylist(_)) => {},
        _ => panic!("Expected SongAlreadyInPlaylist error"),
    }
}

#[test]
fn test_play_song_success() {
    let mut app = MusicApp::new();
    app.create_playlist("Rock").unwrap();
    app.add_song("Rock", Song {
        title: "Test Song".to_string(),
        artist: "Test Artist".to_string(),
    }).unwrap();
    let result = app.play_song("Rock", "Test Song", true);
    assert!(result.is_ok());
}

#[test]
fn test_play_song_no_internet() {
    let mut app = MusicApp::new();
    app.create_playlist("Rock").unwrap();
    app.add_song("Rock", Song {
        title: "Test Song".to_string(),
        artist: "Test Artist".to_string(),
    }).unwrap();
    let result = app.play_song("Rock", "Test Song", false);
    assert!(result.is_err());
    match result {
        Err(MusicError::NoInternetConnection) => {},
        _ => panic!("Expected NoInternetConnection error"),
    }
}

#[test]
fn test_play_nonexistent_song() {
    let mut app = MusicApp::new();
    app.create_playlist("Rock").unwrap();
    let result = app.play_song("Rock", "Nonexistent", true);
    assert!(result.is_err());
    match result {
        Err(MusicError::SongNotFound(_)) => {},
        _ => panic!("Expected SongNotFound error"),
    }
}

#[test]
fn test_get_first_song_from_empty_playlist() {
    let mut app = MusicApp::new();
    app.create_playlist("Empty").unwrap();
    let result = app.get_first_song("Empty");
    assert!(result.is_err());
    match result {
        Err(MusicError::EmptyPlaylist(_)) => {},
        _ => panic!("Expected EmptyPlaylist error"),
    }
}

#[test]
fn test_user_registration() {
    let mut app = MusicApp::new();
    let result = app.register_user("alice", "password123");
    assert!(result.is_ok());
}

#[test]
fn test_duplicate_user_registration() {
    let mut app = MusicApp::new();
    app.register_user("alice", "password123").unwrap();
    let result = app.register_user("alice", "newpassword");
    assert!(result.is_err());
}

#[test]
fn test_login_success() {
    let mut app = MusicApp::new();
    app.register_user("alice", "password123").unwrap();
    let result = app.login("alice", "password123");
    assert!(result.is_ok());
    assert_eq!(app.get_current_user(), Some(&"alice".to_string()));
}

#[test]
fn test_login_wrong_password() {
    let mut app = MusicApp::new();
    app.register_user("alice", "password123").unwrap();
    let result = app.login("alice", "wrongpassword");
    assert!(result.is_err());
    match result {
        Err(MusicError::AuthenticationFailed) => {},
        _ => panic!("Expected AuthenticationFailed error"),
    }
}

#[test]
fn test_login_nonexistent_user() {
    let mut app = MusicApp::new();
    let result = app.login("nonexistent", "password");
    assert!(result.is_err());
    match result {
        Err(MusicError::InvalidUser(_)) => {},
        _ => panic!("Expected InvalidUser error"),
    }
}

#[test]
fn test_list_songs() {
    let mut app = MusicApp::new();
    app.create_playlist("Rock").unwrap();
    app.add_song("Rock", Song {
        title: "Song 1".to_string(),
        artist: "Artist 1".to_string(),
    }).unwrap();
    app.add_song("Rock", Song {
        title: "Song 2".to_string(),
        artist: "Artist 2".to_string(),
    }).unwrap();
    
    let songs = app.list_songs("Rock").unwrap();
    assert_eq!(songs.len(), 2);
}

#[test]
fn test_question_mark_operator_propagation() {
    fn complex_operation(app: &mut MusicApp) -> Result<(), MusicError> {
        app.create_playlist("Test")?;
        app.add_song("Test", Song {
            title: "Song".to_string(),
            artist: "Artist".to_string(),
        })?;
        app.play_song("Test", "Song", true)?;
        Ok(())
    }
    
    let mut app = MusicApp::new();
    let result = complex_operation(&mut app);
    assert!(result.is_ok());
}

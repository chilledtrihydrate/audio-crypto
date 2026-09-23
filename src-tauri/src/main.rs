// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::time::Instant;
use serde::{Deserialize, Serialize};
use rand::RngCore;
use rsa::{Pkcs1v15Encrypt, RsaPrivateKey, RsaPublicKey};
use rsa::pkcs8::{EncodePrivateKey, EncodePublicKey, DecodePrivateKey, DecodePublicKey};
use aes_gcm::{aead::{Aead, AeadCore, KeyInit, OsRng}, Aes256Gcm, Nonce};
use zeroize::Zeroize;
use argon2::{
    password_hash::{
        PasswordHash, PasswordHasher, PasswordVerifier, SaltString
    },
    Argon2
};
use std::path::PathBuf;

pub type AesKey = [u8; 32];

pub fn round_to_decimals(n: f64, decimals: u32) -> f64 {
    let multiplier = 10f64.powi(decimals as i32);
    (n * multiplier).round() / multiplier
}

#[tauri::command]
fn save_uploaded_file(filename: String, data: Vec<u8>) -> Result<String, String> {
    let project_dir = std::env::current_dir()
        .map_err(|e| e.to_string())?
        .parent()
        .ok_or("No parent dir".to_string())?
        .to_path_buf()
        .join("uploaded");
    std::fs::create_dir_all(&project_dir).map_err(|e| e.to_string())?;
    let filepath = project_dir.join(filename);
    std::fs::write(&filepath, data).map_err(|e| e.to_string())?;
    Ok(filepath.to_string_lossy().to_string())
}

#[derive(Serialize, Deserialize)]
pub struct CryptoTimings {
    pub keygen_ms: f64,
    pub aes_enc_ms: f64,
    pub rsa_enc_ms: f64,
    pub aes_dec_ms: f64,
    pub rsa_dec_ms: f64,
    pub total_ms: f64,
}

pub fn aes_keygen() -> AesKey {
    let mut key = [0u8; 32]; // 256-bit key
    OsRng.fill_bytes(&mut key);
    key
}

pub fn rsa_keygen(bits: usize) -> Result<(String, String), String> {
    let mut rng = OsRng;
    let priv_key = RsaPrivateKey::new(&mut rng, bits)
        .map_err(|e| e.to_string())?;
    let pub_key = RsaPublicKey::from(&priv_key);
    
    let priv_pem = priv_key.to_pkcs8_pem(
        rsa::pkcs8::LineEnding::LF
    ).map_err(|e| e.to_string())?;
    
    let pub_pem = pub_key.to_public_key_pem(
        rsa::pkcs8::LineEnding::LF
    ).map_err(|e| e.to_string())?;
    
    Ok((priv_pem.to_string(), pub_pem.to_string()))
}

pub fn aes_enc(key: &AesKey, plaintext: &[u8]) -> Result<Vec<u8>, String> {
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|_| "Invalid key length".to_string())?;
    let nonce = Aes256Gcm::generate_nonce(&mut OsRng);
    let ciphertext = cipher.encrypt(&nonce, plaintext)
        .map_err(|e| e.to_string())?;
    
    let mut output = Vec::new();
    output.extend_from_slice(&nonce);
    output.extend_from_slice(&ciphertext);
    Ok(output)
}

pub fn aes_dec(key: &AesKey, data: &[u8]) -> Result<Vec<u8>, String> {
    if data.len() < 12 { 
        return Err("Data too short for nonce".to_string()); 
    }
    let (nonce, ciphertext) = data.split_at(12);
    
    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|_| "Invalid key length".to_string())?;
    cipher.decrypt(Nonce::from_slice(nonce), ciphertext)
        .map_err(|e| e.to_string())
}

pub fn rsa_enc(pub_pem: &str, plaintext: &[u8]) -> Result<Vec<u8>, String> {
    let pub_key = RsaPublicKey::from_public_key_pem(pub_pem)
        .map_err(|e| e.to_string())?;
    let mut rng = OsRng;
    pub_key.encrypt(&mut rng, Pkcs1v15Encrypt, plaintext)
        .map_err(|e| e.to_string())
}

pub fn rsa_dec(priv_pem: &str, ciphertext: &[u8]) -> Result<AesKey, String> {
    let private_key = RsaPrivateKey::from_pkcs8_pem(priv_pem)
        .map_err(|e| e.to_string())?;
    
    let decrypted = private_key
        .decrypt(Pkcs1v15Encrypt, ciphertext)
        .map_err(|e| e.to_string())?;
    
    decrypted.try_into()
        .map_err(|_| "RSA decrypted wrong size AES key".to_string())
}

#[tauri::command]
fn encrypt(filename: String) -> Result<(String, String, CryptoTimings), String> {
    // ensure directories exist
    let project_dir = std::env::current_dir()
        .map_err(|e| e.to_string())?
        .parent()
        .ok_or("No parent dir".to_string())?
        .to_path_buf();

    let enc_dir = project_dir.join("encrypted");
    let keys_dir = enc_dir.join("keys");

    std::fs::create_dir_all(&keys_dir).map_err(|e| e.to_string())?;
    
    // read uploaded sound file
    let uploaded_dir = project_dir.join("uploaded");
    let audio_path = uploaded_dir.join(&filename);
    let audio_bytes = std::fs::read(&audio_path).map_err(|e| e.to_string())?;
    
    // timer + keygen 
    let start_keygen = Instant::now();
    let (rsa_priv_pem, rsa_pub_pem) = rsa_keygen(2048)?;
    let mut aes_key = aes_keygen();
    let keygen_ms = round_to_decimals(start_keygen.elapsed().as_micros() as f64 / 1000.0, 1);
    
    // timer + AES encrypt
    let start_aes = Instant::now();
    let enc_audio = aes_enc(&aes_key, &audio_bytes)?;
    let aes_enc_ms = round_to_decimals(start_aes.elapsed().as_micros() as f64 / 1000.0, 1);
    
    // timer + RSA encrypts AES key
    let start_rsa = Instant::now();
    let wrapped_key = rsa_enc(&rsa_pub_pem, &aes_key)?;
    let rsa_enc_ms = round_to_decimals(start_rsa.elapsed().as_micros() as f64 / 1000.0, 1);
    
    aes_key.zeroize(); // delete AES key from memory
    std::fs::remove_file(&audio_path).ok(); // deletes sound file from disk
    
    // store encrypted file and encrypted AES key
    let enc_audio_path = enc_dir.join(format!("{}_enc.mp3", filename.replace(".mp3", "")));
    let key_path = keys_dir.join(format!("{}_key.bin", filename.replace(".mp3", "")));
    let priv_key_path = keys_dir.join(format!("{}_priv.pem", filename.replace(".mp3", "")));
    
    std::fs::write(&enc_audio_path, enc_audio)
        .map_err(|e| e.to_string())?;
    std::fs::write(&key_path, wrapped_key)
        .map_err(|e| e.to_string())?;
    std::fs::write(&priv_key_path, rsa_priv_pem.as_bytes())
        .map_err(|e| e.to_string())?;

    let total_ms = round_to_decimals(keygen_ms + aes_enc_ms + rsa_enc_ms, 1);
    let timings = CryptoTimings { 
        keygen_ms, aes_enc_ms, rsa_enc_ms, aes_dec_ms: 0.0, rsa_dec_ms: 0.0, total_ms 
    };
    
    Ok((enc_audio_path.to_string_lossy().to_string(),
        priv_key_path.to_string_lossy().to_string(),
        timings))
}

#[tauri::command]
fn decrypt(filename: String) -> Result<(String, CryptoTimings), String> {
    let project_dir = std::env::current_dir()
        .map_err(|e| e.to_string())?
        .parent()
        .ok_or("No parent dir".to_string())?
        .to_path_buf();
    
    let enc_dir = project_dir.join("encrypted");
    let keys_dir = enc_dir.join("keys");

    let name = filename.replace("_enc.mp3", "");
    let enc_path = enc_dir.join(&filename);
    let key_path = keys_dir.join(format!("{}_key.bin", name));

    let priv_pem_path = keys_dir.join(format!("{}_priv.pem", name));
    let rsa_priv_pem = std::fs::read_to_string(&priv_pem_path)
        .map_err(|e| format!("Private key not found: {}", e))?;

    let enc_audio = std::fs::read(&enc_path).map_err(|e| e.to_string())?;
    let wrapped_key = std::fs::read(&key_path).map_err(|e| e.to_string())?;

    // timer + RSA decrypts AES key
    let start_rsa = Instant::now();
    let mut aes_key = rsa_dec(&rsa_priv_pem, &wrapped_key)?;
    let rsa_dec_ms = round_to_decimals(start_rsa.elapsed().as_micros() as f64 / 1000.0, 1);

    // timer + AES decrypts audio file
    let start_aes = Instant::now();
    let original_audio = aes_dec(&aes_key, &enc_audio)?;
    let aes_dec_ms = round_to_decimals(start_aes.elapsed().as_micros() as f64 / 1000.0, 1);
    
    // clean up keys from memory
    aes_key.zeroize();
    let mut wrapped_key_zero = wrapped_key;
    wrapped_key_zero.zeroize();

    // delete keys from file system
    let _ = std::fs::remove_file(&key_path);
    let _ = std::fs::remove_file(&priv_pem_path); 

    let dec_dir = project_dir.join("decrypted");
    std::fs::create_dir_all(&dec_dir)
        .map_err(|e| e.to_string())?;
    
    let dec_path = dec_dir.join(format!("{}.mp3", name));
    std::fs::write(&dec_path, original_audio)
        .map_err(|e| e.to_string())?;

    let total_ms = round_to_decimals(rsa_dec_ms + aes_dec_ms, 1);
    let timings = CryptoTimings { 
        keygen_ms: 0.0, aes_enc_ms: 0.0, rsa_enc_ms: 0.0, aes_dec_ms, rsa_dec_ms, total_ms
    };
    
    Ok((dec_path.to_string_lossy().to_string(), timings))
}

#[tauri::command]
fn list_encrypted_files() -> Result<Vec<String>, String> {
    let project_dir = std::env::current_dir()
        .map_err(|e| e.to_string())?
        .parent()
        .ok_or("No parent dir".to_string())?
        .to_path_buf();
    
    let enc_dir = project_dir.join("encrypted");
    let keys_dir = enc_dir.join("keys");

    if !enc_dir.exists() {
        return Ok(vec![]);
    }
    
    let mut files = vec![];
    for entry in std::fs::read_dir(&enc_dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        
        if path.extension().map_or(false, |ext| ext == "mp3"){
            let filename = path.file_name().unwrap().to_string_lossy().to_string();
            let name = filename.replace("_enc.mp3", "");

            let key_path = keys_dir.join(format!("{}_key.bin", name));
            let priv_path = keys_dir.join(format!("{}_priv.pem", name));
            
            if key_path.exists() && priv_path.exists() {
                files.push(filename);
            }
        }
    }
    
    Ok(files)
}

// for playing audio on dec_result.js
#[tauri::command]
fn serve_file(path: String) -> Result<Vec<u8>, String> {
    let project_dir = std::env::current_dir()
        .map_err(|e| e.to_string())?
        .parent()
        .ok_or("No parent dir".to_string())?
        .to_path_buf();
    
    let full_path = project_dir.join(path.trim_start_matches('/'));
    if !full_path.exists() {
        return Err("File not found".to_string());
    }
    
    std::fs::read(full_path).map_err(|e| e.to_string())
}

// master password handling
fn get_pwd_hash_path() -> Result<PathBuf, String> {
    let project_dir = std::env::current_dir()
        .map_err(|e| e.to_string())?
        .parent()
        .ok_or("No parent dir")?
        .to_path_buf();
    
    let appdata = project_dir.join("appdata");
    std::fs::create_dir_all(&appdata).map_err(|e| e.to_string())?;
    
    Ok(appdata.join("master_pwd"))
}

#[tauri::command]
fn check_pwd_exists() -> Result<bool, String> {
    let path = get_pwd_hash_path()?;
    Ok(path.exists())
}

#[tauri::command]
fn setup_master_pwd(pwd: String) -> Result<(), String> {
    if pwd.len() < 8 {
        return Err("Password must be at least 8 characters".to_string());
    }
    
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2
        .hash_password(pwd.as_bytes(), &salt)
        .map_err(|e| e.to_string())?
        .to_string();
    
    let path = get_pwd_hash_path()?;
    std::fs::write(&path, hash).map_err(|e| e.to_string())?;
    
    Ok(())
}

#[tauri::command]
fn verify_master_pwd(pwd: String) -> Result<bool, String> {
    let argon2 = Argon2::default();
    let path = get_pwd_hash_path()?;
    let stored_hash = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    
    let parsed_hash = PasswordHash::new(&stored_hash)
        .map_err(|e| e.to_string())?;
    
    let matches = argon2
        .verify_password(pwd.as_bytes(), &parsed_hash)
        .is_ok();
    
    Ok(matches)
}

#[tauri::command]
fn change_master_pwd(old_pwd: String, new_pwd: String) -> Result<(), String> {
    let argon2 = Argon2::default();
    // verify old password
    let path = get_pwd_hash_path()?;
    let stored_hash = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
    
    let parsed_hash = PasswordHash::new(&stored_hash)
        .map_err(|e| e.to_string())?;
    
    if argon2.verify_password(old_pwd.as_bytes(), &parsed_hash).is_err() {
        return Err("Current password is incorrect".to_string());
    }
    
    // set new password
    if new_pwd.len() < 8 {
        return Err("New password must be at least 8 characters".to_string());
    }
    
    let salt = SaltString::generate(&mut OsRng);
    let hash = argon2
        .hash_password(new_pwd.as_bytes(), &salt)
        .map_err(|e| e.to_string())?
        .to_string();
    
    std::fs::write(&path, hash).map_err(|e| e.to_string())?;
    
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            save_uploaded_file, encrypt, decrypt, list_encrypted_files, serve_file, 
            check_pwd_exists, setup_master_pwd, verify_master_pwd, change_master_pwd,
            ])
        .run(tauri::generate_context!())
        .expect("error running tauri application");
}
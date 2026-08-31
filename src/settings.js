const { invoke } = window.__TAURI__.core;

window.addEventListener('DOMContentLoaded', async () => {
    const confirmBtn = document.getElementById('confirm');
    
    confirmBtn.onclick = async () => {
    const oldPwd = document.getElementById('old-password-input').value;
    const newPwd = document.getElementById('new-password-input').value;
    
    if (oldPwd.length < 8 || newPwd.length < 8) {
        alert('Passwords must be at least 8 characters');
        return;
    }
    
    try {
        await invoke('change_master_pwd', { oldPwd, newPwd });
        alert('Password changed successfully!');
        window.location.href = 'index.html';
    } catch (e) {
        alert(e);
    }
    };
});
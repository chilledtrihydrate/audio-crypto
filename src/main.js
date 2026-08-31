const { invoke } = window.__TAURI__.core;

window.addEventListener('DOMContentLoaded', async () => {
    const verifySect = document.getElementById('verify-sect');
    const confirmBtn = verifySect.querySelector('button');
    
    const exists = await invoke('check_pwd_exists');
    if (!exists) {
        verifySect.querySelector('p').innerHTML = 'Create an 8+ character <span class="hl-k">master password</span>.';
        const warning = document.createElement('p');
        warning.innerHTML = 'If <span class="hl-k">master password</span> is lost, there is <b><span class="hl-k">no way</span></b> to recover it.';
        verifySect.insertBefore(warning, confirmBtn.parentNode);
        confirmBtn.innerHTML = '<i class="fa-solid fa-key"></i>Create';
        confirmBtn.onclick = async () => {
            const pwd = document.getElementById('password-input').value;
            if (pwd.length < 8) {
                alert('Password must be at least 8 characters');
                return;
            }
            try {
                await invoke('setup_master_pwd', { pwd });
                window.location.href = 'index.html';
            } catch (e) {
                alert(e);
            }
        };
    } else {
        confirmBtn.onclick = async () => {
            const pwd = document.getElementById('password-input').value;
            if (pwd.length < 8) {
                alert('Password must be at least 8 characters');
                return;
            }
            const result = await invoke('verify_master_pwd', { pwd });
            if (result) {
                window.location.href = 'menu.html';
            } 
            else {
                alert('Wrong password');
            }
        };
    }
});
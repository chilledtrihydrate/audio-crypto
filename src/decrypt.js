const { invoke } = window.__TAURI__.core;

document.addEventListener('DOMContentLoaded', async () => {
    try {
        const encFiles = await invoke('list_encrypted_files');
        
        const container = document.getElementById('encrypted-files');
        
        if (encFiles.length === 0) {
            container.innerHTML = '<p>No encrypted files found. Encrypt first.</p>';
            return;
        }
        encFiles.forEach(filename => {
            const fileBlock = document.createElement('div');
            fileBlock.className = 'dir-file-block';
            fileBlock.innerHTML = `
                <p>${filename}</p>
                <button class="decrypt" onclick="decryptFile('${filename}')" title="Decrypt ${filename}">
                    <i class="fa-solid fa-lock-open"></i>Decrypt
                </button>
            `;
            container.appendChild(fileBlock);
        });
        
    } catch (error) {
        console.error('Failed to load files:', error);
        document.getElementById('encrypted-files').innerHTML = 
            '<p>Failed to load encrypted files.</p>';
    }
});

window.decryptFile = async function(filename) {
    const btn = event.target.closest('.decrypt');
    btn.disabled = true;
    btn.innerHTML = '<i class="fa-solid fa-spinner fa-spin"></i>Decrypting...';
    
    try {
        const [decPath, timings] = await invoke('decrypt', { 
            filename
        });
        
        localStorage.setItem('decFilename', filename);
        localStorage.setItem('decTimings', JSON.stringify(timings));
        localStorage.setItem('decPath', decPath);
        window.location.href = 'dec_result.html';
        
    } catch (error) {
        console.error('Decrypt failed:', error);
        alert('Decrypt failed: ' + error);
        btn.disabled = false;
        btn.innerHTML = '<i class="fa-solid fa-lock-open"></i>Decrypt';
    }
};
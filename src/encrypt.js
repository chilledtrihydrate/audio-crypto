const { invoke } = window.__TAURI__.core;

document.addEventListener('DOMContentLoaded', () => {
  const fileInput = document.getElementById('file-upload');
  const fileNameSpan = document.querySelector('.file-name');
  const encryptBtn = document.querySelector('.encrypt');

  let currentFilename = null;

  fileInput.addEventListener('change', async (event) => {
    const file = event.target.files[0];
    if (!file || 
        !file.name.toLowerCase().endsWith('.mp3') || 
        file.type !== 'audio/mpeg') {
      fileInput.value = '';
      return;
    }

    currentFilename = file.name;
    fileNameSpan.textContent = file.name;

    const arrayBuffer = await file.arrayBuffer();
    const bytes = new Uint8Array(arrayBuffer);

    try {
      await invoke('save_uploaded_file', { 
        filename: file.name, 
        data: Array.from(bytes) 
      });
      console.log('Saved to uploaded/');
      encryptBtn.disabled = false;
    } catch (error) {
      console.error('Error:', error);
    }
  });

  encryptBtn.addEventListener('click', async () => {
    if (!currentFilename) {
      alert('Please upload a file first.');
      return;
    }

    encryptBtn.disabled = true;
    encryptBtn.innerHTML = '<i class="fa-solid fa-spinner fa-spin"></i> Encrypting...';

    try {
      const [encPath, privPath, timings] = await invoke('encrypt', { 
        filename: currentFilename 
      });

      localStorage.setItem('encFilename', currentFilename);
      localStorage.setItem('encPath', encPath);
      localStorage.setItem('privPath', privPath);
      localStorage.setItem('encTimings', JSON.stringify(timings));
      
      console.log('Encryption complete.', timings);
      window.location.href = 'enc_result.html';

    } catch (error) {
      console.error('Encryption failed:', error);
      alert('Encryption failed: ' + error);
      encryptBtn.disabled = false;
      encryptBtn.innerHTML = '<i class="fa-solid fa-lock"></i> Encrypt';
    }
  });
});
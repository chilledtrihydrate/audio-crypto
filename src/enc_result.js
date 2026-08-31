document.addEventListener('DOMContentLoaded', () => {
    const encTimings = JSON.parse(localStorage.getItem('encTimings') || '{}');
    
    const filename = localStorage.getItem('encFilename') || 'Unknown file';
    const filenameEl = document.getElementById('result-filename');
    if (filenameEl) filenameEl.textContent = filename;

    const timeCells = document.querySelectorAll('td:last-child');
    
    timeCells[0].textContent = `${encTimings.keygen_ms?.toFixed(1) || 0} ms`;  // keygen
    timeCells[1].textContent = `${encTimings.aes_enc_ms?.toFixed(1) || 0} ms`; // AES-GCM
    timeCells[2].textContent = `${encTimings.rsa_enc_ms?.toFixed(1) || 0} ms`; // RSA  
    timeCells[3].textContent = `${encTimings.total_ms?.toFixed(1) || 0} ms`; // total
    
    console.log('Timings loaded:', encTimings);
});
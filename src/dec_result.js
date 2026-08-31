const { invoke } = window.__TAURI__.core; 

let currentAudio = null;

document.addEventListener('DOMContentLoaded', () => {
    const decTimings = JSON.parse(localStorage.getItem('decTimings') || '{}');
    
    const filename = localStorage.getItem('decFilename') || 'Unknown file';
    const filenameEl = document.getElementById('result-filename');
    if (filenameEl) filenameEl.textContent = filename;

    const timeCells = document.querySelectorAll('td:last-child');
    
    timeCells[0].textContent = `${decTimings.rsa_dec_ms?.toFixed(1) || 0} ms`; // RSA  
    timeCells[1].textContent = `${decTimings.aes_dec_ms?.toFixed(1) || 0} ms`; // AES-GCM
    timeCells[2].textContent = `${decTimings.total_ms?.toFixed(1) || 0} ms`; // total
    
    console.log('Timings loaded:', decTimings);

    const decPath = localStorage.getItem('decPath');
    if (decPath) {
        const playBtn = document.getElementById('play-audio');
        playBtn.dataset.audioPath = decPath;
        
        playBtn.addEventListener('click', async () => {
            if (currentAudio && !currentAudio.paused && !currentAudio.ended) {
                currentAudio.pause();
                playBtn.innerHTML = '<i class="fa-solid fa-play"></i>Play Audio';
                playBtn.classList.remove('playing');
                return;
            }

            try {
                playBtn.disabled = true;
                playBtn.innerHTML = '<i class="fa-solid fa-spinner fa-spin"></i>Loading...';
                
                const audioData = await invoke('serve_file', { 
                    path: playBtn.dataset.audioPath 
                });
                
                const audioBlob = new Blob([new Uint8Array(audioData)], { 
                    type: 'audio/mpeg' 
                });
                
                currentAudio = new Audio(URL.createObjectURL(audioBlob));
                
                currentAudio.play().catch(e => console.error('Play error:', e));
                playBtn.innerHTML = '<i class="fa-solid fa-pause"></i>Stop';
                playBtn.classList.add('playing');
                
                currentAudio.addEventListener('ended', () => {
                    playBtn.innerHTML = '<i class="fa-solid fa-play"></i>Play Audio';
                    playBtn.classList.remove('playing');
                });
                
                currentAudio.addEventListener('error', (e) => {
                    console.error('Audio error:', e);
                    playBtn.innerHTML = '<i class="fa-solid fa-exclamation"></i>Error';
                    playBtn.classList.remove('playing');
                });
                
            } catch (error) {
                console.error('Audio failed:', error);
                playBtn.innerHTML = '<i class="fa-solid fa-exclamation"></i>Error';
            } finally {
                playBtn.disabled = false;
            }
        });
    }
});
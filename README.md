# audio-crypto
> The cryptography algorithm implementations are the author's own work, adapted from a previous independent project titled [text-crypto](https://github.com/chilledtrihydrate/text-crypto). AI assistance was used for UI-related functions such as listing encrypted files, serving audio files, and master password mechanism. The decision to omit a "forget password" recovery option, based on KeePass 2's design, and the usage of Argon2 for key derivation were the author's own decisions. UI design and code are also entirely the author's work.

## Table of Contents
  - [Overview](#overview)
    - [Motivation](#motivation)
    - [Objectives](#objectives)
    - [Scope and Limitations](#scope-and-limitations)
      - [Scope](#scope)
      - [Limitation](#limitation)
    - [Demo Screenshots](#demo-screenshots)
  - [Cryptographic Design](#cryptographic-design)
  - [Performance Evaluation](#performance-evaluation)
    - [Testing Environment](#testing-environment)
    - [Methodology](#methodology)
    - [Testing Result](#testing-result)
      - [Execution time Evaluation](#execution-time-evaluation)
      - [Variability Analysis](#variability-analysis)
      - [Throughput Calculation](#throughput-calculation)
  - [Future Work and Research Gaps](#future-work-and-research-gaps)

## Overview
### Motivation
The usage of voice-enabled technologies has raised concerns regarding the confidentiality of recorded conversations, including the risk of unintended activation caused by false wake-word detection that potentially cause surrounding speech to be recorded without the user's intended consent[^1]. Protecting stored voice recordings with encryption can reduce the risk of unauthorised access.

Previous related studies have demonstrated the use of AES, RSA, and hybrid encryption methods for protecting audio and text files. AES-based encryption can preserve the quality of decrypted audio, while hybrid AES-RSA approaches can provide stronger security with better performance than RSA-only encryption. However, some studies use a single encryption algorithm, making them less suitable for combining efficient data encryption with secure key protection. Other studies implemented hybrid encryption in Python, without RSA decryption optimisation using the Chinese Remainder Theorem. In addition, the key generation process and entropy source are not clearly described in some studies, making the security of generated keys difficult to assess.

This project addresses these gaps by implementing an AES-RSA hybrid cryptosystem in Rust. AES-256-GCM is used to encrypt the audio files, while RSA-2048 is used to encrypt the AES key. RSA decryption uses Chinese Remainder Theorem optimisation. AES key and RSA keypairs were generated using kernel-level  cryptographically secure pseudorandom number generator (CSPRNG). Rust was selected because of the high performance and memory safety that it provided, making it suitable for an efficiency-oriented cryptography implementation.

### Objectives
This project aims to:
- Implement AES-256-GCM for audio file encryption.
- Implement RSA-2048 for AES-key encryption.
- Measure key generation, encryption, and execution times.
- Analyse execution tume variation using averages and standard deviations (for the smallest and largest file specifically).
- Calculate encryption throughput of the hybrid cryptosystem.

### Scope and Limitations
#### Scope
- The project is an offline desktop prototype developed in Rust with Tauri as a frontend.
- The implementation focuses on an AES-RSA hybrid encryption architecture: AES-256-GCM is used to encrypt the audio files, while RSA-2048 is used to encrypt the AES key. RSA decryption uses CRT-based optimisation provided by the selected Rust cryptographic library.
- The application accepts uploaded MP3 files and does not perform real-time audio encryption.
- The evaluation uses 20 researcher-provided text-to-speech audio files, with file sizes ranging from 56 KB to 5,159 KB.

#### Limitation
- This research focuses on algorithmic implementation and performance analysis, not a formal security proof, implementation audit, or comprehensive key-management study.
- The results reflect a small, controlled dataset of text-to-speech MP3 files, and may not generalise to other audio types, formats, or larger files.
- The evaluation concerns offline file encryption and does not assess streaming, real-time processing, networked environment, or cloud storage.
- Variability analysis is done towards the smallest and largest file.

### Demo Screenshots
This section shows the prototype application's interfaces, as well as the application's flow.

![Master password setup interface](docs/images/create-master-password.png)

**Figure 1. Master password setup interface.**

On first launch, the software displays a master password setup page, as shown in Figure 1. This master password must be remembered by user, as it cannot be recovered if forgotten.

![Log in with master password interface](docs/images/enter-master-password.png)

**Figure 2. Log in with master password interface.**

After setting the master password, the user must log in with the same password in order to access the main features of the software.

![Main menu interface](docs/images/main-menu.png)

**Figure 3. Main menu interface.**

The main menu presents buttons for each features: encryption, decryption, and change master password.

![Encryption interface](docs/images/encryption-menu.png)

**Figure 4. Encryption interface.**

The user uploads the MP3 file using the "upload" button.

![Encryption result interface](docs/images/encryption-results.png)

**Figure 5. Encryption result interface.**

The encryption result statistics are displayed after the encryption process is complete

![Decryption interface](docs/images/decryption-menu.png)

**Figure 6. Decryption interface.**

The user selects the encrypted file they wish to decrypt.

![Decryption result interface](docs/images/decryption-results.png)

**Figure 7. Decryption result interface.**

The decryption result statistics are displayed after the decryption process is complete.

![Master password management interface](docs/images/change-master-password.png)

**Figure 8. Master password management interface.**

The user are able to change the master password if desired. The user has to log back in after changing the password. The login page is shown in Figure 2.

## Cryptographic Design
The cryptographic design of this research's prototype software will be explained with an encryption and decryption block diagrams as shown on Figure 9 and Figure 10.

![Encryption block diagram](docs/images/cryptographic-design_enc.png)

**Figure 9. Encryption block diagram.**

In this prototype application, AES-256-GCM is used to encrypt the MP3 audio file, while RSA-2048 encrypted the AES key using its public key. The resulting encrypted audio data and RSA-wrapped AES key are stored separately.

![Decryption block diagram](docs/images/cryptographic-design_dec.png)

**Figure 10. Decryption block diagram.**

During decryption, the AES key is recovered using the library’s RSA-2048 with CRT-based optimisation. The recovered AES key is later used by AES-256-GCM restoring the original audio file.

### Cryptographic Considerations
RSAES-PKCS1-v1_5 is a standardised RSA encryption scheme, however RSA-OAEP is generally preferred for new RSA encryption designs. This prototype does not claim formal security-proof coverage, implementation-audit coverage, or resistance to attacks such as padding-oracle attacks. Future work should evaluate RSA-OAEP, including defined parameters such as the hash function and mask generation function.

## Performance Evaluation
### Testing Environment
| Component         | Specification                           |
| :---------------- | :-------------------------------------- |
| Operation System | Windows 11 10.0 build 226311            |
| RAM               | 16 GB                                   |
| Processor         | Intel Core i5-11300H @ 3.10GHz (8 CPUs) |
| Rust              | 1.92.0                                  |
| Cargo             | 1.92.0                                  |
| Tauri CLI         | 2.10.0                                  |

### Methodology
The testing methodology of this research is a non-functional testing with the following metrics:
- Execution of key generation, AES-256-GCM encryption, RSA-2048 encryption, RSA-2048 decryption, AES-256-GCM decryption, and total execution time.
- Variability analysis based on the mean and standard deviation of execution times for the smallest and largest files. Each operation was repeated 10 times to limit excessive storage-device workload.
- Encryption throughput of the AES-RSA hybrid cryptosystem is calculated using the following formula:

$$\text{Throughput} = \frac{\text{Data size (MB)}}{\text{Encryption time (s)}}$$

Throughput will be presented in megabytes per second (MB/s)

### Testing Result
File sizes are presented in kilobytes (KB), and execution times are presented in milliseconds (ms). End-to-end time includes key generation, encryption, and decryption. If a table uses different units of measurement, the unit is specified in the table header.

#### Execution time Evaluation
Table 1 presents the execution time for each file sizes across all processing stages. Individual measurements are presented because the results showed jitter between some neighbouring file sizes, specifically Files 6 and 7, Files 11 and 12, as well as Files 19 and 20. The detailed values support the discussion of key generation variability, encryption and decryption patterns, and end-to-end execution time.

**Table 1. Execution time table**

![Execution time table](docs/images/execution-time.png)

Key generation time showed no correlation with file size. Key generation latency is not an indicator of security, security instead depends on the entropy of the Random Number Generator (RNG). This project used `OsRng` for generating keys and nonces. AES-256-GCM encryption and decryption time increase with file size, while RSA-2048 encryption and decryption time is relatively constant with approcimately 1 ms of latency.

AES-256-GCM encryption also showed jitter where smaller file required more time to encrypt than the neighbouring larger file, as observed on Files 6 and 7, and on Files 19 and 20. This jitter may have been caused by the nonce generation during the AES-256-GCM encryption process, as secure RNG implementation introduce additional overhead[^2]. RSA-2048 times remain relatively constant because RSA-2048 encrypts the data of the same size across all files (256 bits AES key).

Smaller variations were also observed during AES-256-GCM decryption. In particular, files 6 and 11 took slightly longer to decrypt than the next larger files (files 7 and 12 respectively). These variations may have been caused by operation system scheduling, CPU cache, or overhead during authentication tag verification.

#### Variability Analysis
Tables 2 and 3 show the execution times for the smallest file (56 KB) and largest file (5,159 KB), with each operation repeated 10 times.

**Table 2. File 1 variability analysis table.**

![File 1 variability analysis table](docs/images/file-1-variability.png)


**Table 3. File 20 variability analysis table.**

![File 20 variability analysis table](docs/images/file-20-variability.png)

Key generation time showed a relatively high standard deviation, with 115.16 ms for File 1, and 186.70 for File 20. This variability is caused by the kernel-level CSPRNG implementation. In this prototype application, each encryption operation generates a new AES key and RSA key pair, even when the same file is used.

The standard deviation of AES-256-GCM encryption time was 0.10 for File 1 and 0.65 ms for File 20. This variation may be caused by generating a new nonce for each encryption operation, even when the same data is encrypted. This approach prevents nonce reuse, which can expose relationships between ciphertexts and create security vulnerabilities when reused [^3].

The average RSA encryption time was the same for both File 1 and File 20: 0.35 ms. The standard deviation in RSA-2048 encryption process were small: 0.07 ms for File 1 and 0.05 ms for File 20. This consistency is expected because RSA encrypts only the AES key, which always has the same size (256 bits). The remaining variation represented by relative standard deviations of 19.17% and 14.29% may be caused by operating system scheduling. Similar behaviour was observed during RSA decryption with CRT optimisation. The relative values of RSA-CRT decryption were lower than RSA encryption because RSA decryption had higher average execution times: 2.45 ms for File 1 and 2.42 ms for File 20.

The standard deviation of AES-256-GCM for File 1 was $1.38778 \times 10^{-17}$ ms, which is mathematically close to zero. Its relative standard deviation was therefore 0%, indicating that the measured decryption times were effectively identical. For File 20, the standard deviation was 0.41 ms, with average decryption time of 7.31 ms. This produced a relatively small standard deviation of 5.62%. The remaining variation may be caused by operation system scheduling, CPU cache behaviour, or authentication tag verification overhead.

#### Throughput Calculation
Encryption throughput was calculated using the results of the variability analysis, and the following formula:

$$\text{Throughput} = \frac{\text{Data size (MB)}}{\text{Encryption time (s)}}$$

**Table 4. Throughput calculation for File 1.**

![File 1 throughput calculation table](docs/images/file-1-throughput.png)


**Table 5. Throughput calculation for File 20.**

![File 20 throughput calculation table](docs/images/file-20-throughput.png)

This prototype AES-RSA cryptosystem achieved a throughput of 103.18 MB/s for File 1, and 539.99 MB/s for File 20. For File 1, RSA encryption contributed a relatively large proportion of the total execution time compared to the AES algorithm. Asymmetric cryptographic algorithms impose a greater computational load, resulting in lower throughput [^4]. Consequently, File 1 had a lower throughput than File 20. For File 20, the execution time was dominated by AES rather than RSA. Symmetric cryptographic algorithms such as AES provide higher throughput [^5].

## Future Work and Research Gaps
This research focused on implementation and performance evaluation of an AES-RSA hybrid audio encryption architecture on an offline desktop prototype application. Key management was outside of the primary scope of the research. Although the application generates a new AES key, AES-GCM nonces, and RSA key pair for each encryption operation using a kernel-level CSPRNG, comprehensive key management is outside of the scope of the current implementation. The prototype application does not define secure mechanisms for key storage, access control, backup, recovery, rotation, revocation, or destruction. Consequently, cryptographic keys remain accessible through the user's file system.

Future work should investigate:
- More secure key storage.
- Protection against unauthorised local access.
- Key life cycle management including: generation, use, rotation, backup, recovery, revocation, and destruction.
- Usability and performance trade-offs between stronger key-management mechanisms.
- Revised implementation of RSA-OAEP padding scheme with explicitly documented parameters, such as SHA-256 and MGF1-SHA-256 where appropriate.

A more complete design would begin with an explicit threat model and compare possible approaches such as encrypted key containers. The impact of said approach on encryption and decryption performance could be measured alongside their security and usability properties. 

[^1]: F. Lopez, J. T. Pappas, and D. Yacubian, “Lopez et al. v. Apple Inc., No. 4:19-cv-04577-JSW,” Motion, United States District Court for the Northern District of California, 2025. [Online]. Available: https://www.classaction.org/media/lopez-et-al-v-apple-inc-motion.pdf

[^2]: M. Efendiev and S. Redzkin, “Rekeying Procedure for Side-Channel Resilient NIST SP 800-90A DRBG Algorithms,” 2026 International Russian Smart Industry Conference (SmartIndustryCon), pp. 831–835, Mar. 2026, doi: 10.1109/smartindustrycon68821.2026.11492994.

[^3]: F. Wiemer and A. Zeh, “Enabling Secure Communication for Automotive Endpoint-ECUs through Lightweight-Cryptography,” Dec. 2023, doi: 10.1145/3631204.3631861.

[^4]: J. A. Ojeniyi et al., “Computational Cost Analysis of Symmetric and Asymmetric Cryptographic Algorithms in Real-time Applications for an Optimized Hybrid Approach that Balances Speed and Security,” Advances in Multidisciplinary & Scientific Research Journal Publication, vol. 12, no. 1, pp. 62–80, Mar. 2026, doi: 10.22624/aims/v12n1p5.

[^5]: B. S. Rawat, M. V. Gupta, N. Vishnoi, and R. Sharma, “Cryptographic Techniques for IoT: A Survey of Symmetric, Asymmetric, and Post Quantum Algorithms,” Journal of recent Innovation in computer science technology, vol. 3, no. 2, pp. 12–21, Apr. 2026, doi: 10.70454/jricst.2026.30202.

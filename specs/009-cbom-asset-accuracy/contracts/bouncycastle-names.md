# Contract: Bouncy Castle class names (FR-036)

Data for `rules/algorithm-names.toml`, all with `language = "java"`. The class name stays on the finding as `name-as-written`.
A class that names no algorithm (a padding or buffer wrapper, a provider) is `unspecified`. A mode wrapper is named after its mode, since the cipher is a constructor argument. `DSADigestSigner` is `unspecified` because it accepts any DSA-like signer, including `ECDSASigner`; `PSSSigner` is `PSS` because its cipher is an argument too. Variants with a different output (`SHA1InterleaveDigest`, `TnepresEngine`) keep their own name.

| Asset name | Classes |
|---|---|
| `MD2` | `MD2Digest` |
| `MD4` | `MD4Digest` |
| `MD5` | `MD5Digest` |
| `SHA-1` | `SHA1Digest` |
| `SHA-1-Interleave` | `SHA1InterleaveDigest` |
| `RIPEMD128` | `RIPEMD128Digest` |
| `SHA-224` | `SHA224Digest` |
| `SHA-256` | `SHA256Digest` |
| `SHA-384` | `SHA384Digest` |
| `SHA-512` | `SHA512Digest` |
| `SHA-512/t` | `SHA512tDigest` |
| `SHA3` | `SHA3Digest` |
| `SHAKE` | `SHAKEDigest` |
| `cSHAKE` | `CSHAKEDigest` |
| `Keccak` | `KeccakDigest` |
| `BLAKE2b` | `Blake2bDigest` |
| `BLAKE2bp` | `Blake2bpDigest` |
| `BLAKE2s` | `Blake2sDigest` |
| `BLAKE2sp` | `Blake2spDigest` |
| `BLAKE2xs` | `Blake2xsDigest` |
| `BLAKE3` | `Blake3Digest`, `Blake3Mac` |
| `RIPEMD160` | `RIPEMD160Digest` |
| `RIPEMD256` | `RIPEMD256Digest` |
| `RIPEMD320` | `RIPEMD320Digest` |
| `Whirlpool` | `WhirlpoolDigest` |
| `Tiger` | `TigerDigest` |
| `SM3` | `SM3Digest` |
| `Skein` | `SkeinDigest`, `SkeinMac` |
| `GOST3411` | `GOST3411Digest` |
| `GOST3411-2012-256` | `GOST3411_2012_256Digest` |
| `GOST3411-2012-512` | `GOST3411_2012_512Digest` |
| `DSTU7564` | `DSTU7564Digest`, `DSTU7564Mac` |
| `KangarooTwelve` | `Kangaroo` |
| `ParallelHash` | `ParallelHash` |
| `TupleHash` | `TupleHash` |
| `Haraka-256` | `Haraka256Digest` |
| `Haraka-512` | `Haraka512Digest` |
| `Ascon` | `AsconDigest`, `AsconHash256`, `AsconXof`, `AsconXof128`, `AsconCXof128`, `AsconEngine`, `AsconAEAD128` |
| `PHOTON-Beetle` | `PhotonBeetleDigest`, `PhotonBeetleEngine` |
| `Romulus` | `RomulusDigest`, `RomulusEngine` |
| `SPARKLE` | `SparkleDigest`, `SparkleEngine` |
| `Xoodyak` | `XoodyakDigest`, `XoodyakEngine` |
| `ISAP` | `ISAPDigest`, `ISAPEngine` |
| `DES` | `DESEngine`, `DESKeyGenerator` |
| `3DES` | `DESedeEngine`, `DESedeKeyGenerator`, `DESedeWrapEngine` |
| `RC2` | `RC2Engine`, `RC2WrapEngine` |
| `RC4` | `RC4Engine` |
| `Blowfish` | `BlowfishEngine` |
| `CAST5` | `CAST5Engine` |
| `IDEA` | `IDEAEngine` |
| `Skipjack` | `SkipjackEngine` |
| `ISO9797-Alg3-MAC` | `ISO9797Alg3Mac` |
| `AES` | `AESEngine`, `AESFastEngine`, `AESLightEngine`, `AESWrapEngine`, `AESWrapPadEngine` |
| `ARIA` | `ARIAEngine`, `ARIAWrapEngine`, `ARIAWrapPadEngine` |
| `Camellia` | `CamelliaEngine`, `CamelliaLightEngine`, `CamelliaWrapEngine` |
| `ChaCha` | `ChaChaEngine` |
| `ChaCha20` | `ChaCha7539Engine` |
| `XChaCha20` | `XChaCha20Engine` |
| `Salsa20` | `Salsa20Engine` |
| `XSalsa20` | `XSalsa20Engine` |
| `Serpent` | `SerpentEngine` |
| `Tnepres` | `TnepresEngine` |
| `Twofish` | `TwofishEngine` |
| `SEED` | `SEEDEngine`, `SEEDWrapEngine` |
| `SM4` | `SM4Engine` |
| `Rijndael` | `RijndaelEngine` |
| `SHACAL-2` | `Shacal2Engine` |
| `Noekeon` | `NoekeonEngine` |
| `Threefish` | `ThreefishEngine` |
| `GOST28147` | `GOST28147Engine`, `GOST28147Mac`, `GOST28147WrapEngine`, `CryptoProWrapEngine` |
| `GOST3412-2015` | `GOST3412_2015Engine` |
| `DSTU7624` | `DSTU7624Engine`, `DSTU7624WrapEngine`, `DSTU7624Mac` |
| `CAST6` | `CAST6Engine` |
| `TEA` | `TEAEngine` |
| `XTEA` | `XTEAEngine` |
| `RC5` | `RC532Engine`, `RC564Engine` |
| `RC6` | `RC6Engine` |
| `HC-128` | `HC128Engine` |
| `HC-256` | `HC256Engine` |
| `Grain-128` | `Grain128Engine` |
| `Grain-v1` | `Grainv1Engine` |
| `Grain-128AEAD` | `Grain128AEADEngine` |
| `VMPC` | `VMPCEngine`, `VMPCKSA3Engine`, `VMPCMac` |
| `ISAAC` | `ISAACEngine` |
| `ZUC-128` | `Zuc128Engine`, `Zuc128Mac` |
| `ZUC-256` | `Zuc256Engine`, `Zuc256Mac` |
| `LEA` | `LEAEngine` |
| `Elephant` | `ElephantEngine` |
| `GIFT-COFB` | `GiftCofbEngine` |
| `RFC3394-wrap` | `RFC3394WrapEngine` |
| `RFC5649-wrap` | `RFC5649WrapEngine` |
| `RFC3211-wrap` | `RFC3211WrapEngine` |
| `RSA` | `RSAEngine`, `RSABlindedEngine`, `RSABlindingEngine`, `RSACoreEngine`, `RSADigestSigner`, `RSAKeyPairGenerator`, `RSABlindSignatureClient`, `RSABlindSignatureServer` |
| `RSA-KEM` | `RSAKEMGenerator`, `RSAKEMExtractor`, `RSAKeyEncapsulation` |
| `ElGamal` | `ElGamalEngine`, `ElGamalKeyPairGenerator`, `ElGamalParametersGenerator` |
| `Naccache-Stern` | `NaccacheSternEngine`, `NaccacheSternKeyPairGenerator` |
| `Cramer-Shoup` | `CramerShoupCoreEngine`, `CramerShoupKeyPairGenerator`, `CramerShoupParametersGenerator` |
| `IES` | `IESEngine`, `OldIESEngine`, `EthereumIESEngine` |
| `SM2` | `SM2Engine`, `SM2Signer`, `SM2KeyPairGenerator`, `SM2KeyExchange` |
| `SM9` | `SM9Engine`, `SM9KEMGenerator`, `SM9KEMExtractor`, `SM9Signer`, `SM9KeyExchange`, `SM9EncMasterKeyPairGenerator`, `SM9SigMasterKeyPairGenerator` |
| `ECIES-KEM` | `ECIESKEMGenerator`, `ECIESKEMExtractor`, `ECIESKeyEncapsulation` |
| `SAKKE` | `SAKKEKEMExtractor`, `SAKKEKEMSGenerator` |
| `PSS` | `PSSSigner` |
| `ISO9796-2` | `ISO9796d2Signer`, `ISO9796d2PSSSigner` |
| `X9.31` | `X931Signer` |
| `DSA` | `DSASigner`, `DSAKeyPairGenerator`, `DSAParametersGenerator` |
| `ECDSA` | `ECDSASigner` |
| `ECNR` | `ECNRSigner` |
| `ECGOST3410` | `ECGOST3410Signer` |
| `ECGOST3410-2012` | `ECGOST3410_2012Signer` |
| `GOST3410` | `GOST3410Signer`, `GOST3410KeyPairGenerator`, `GOST3410ParametersGenerator` |
| `DSTU4145` | `DSTU4145Signer`, `DSTU4145KeyPairGenerator` |
| `Ed25519` | `Ed25519Signer`, `Ed25519KeyPairGenerator` |
| `Ed25519ctx` | `Ed25519ctxSigner` |
| `Ed25519ph` | `Ed25519phSigner` |
| `Ed448` | `Ed448Signer`, `Ed448KeyPairGenerator` |
| `Ed448ph` | `Ed448phSigner` |
| `ECCSI` | `ECCSISigner`, `ECCSIKeyPairGenerator` |
| `BIP340` | `BIP340Signer` |
| `BLS` | `BLSSigner`, `BLSKeyPairGenerator` |
| `DH` | `DHAgreement`, `DHBasicAgreement`, `DHUnifiedAgreement`, `DHKeyPairGenerator`, `DHBasicKeyPairGenerator`, `DHParametersGenerator` |
| `ECDH` | `ECDHBasicAgreement`, `ECDHCBasicAgreement`, `ECDHCUnifiedAgreement`, `ECDHCRawAgreement`, `ECDHRawAgreement`, `ECDHCStagedAgreement` |
| `ECMQV` | `ECMQVBasicAgreement`, `ECMQVRawAgreement` |
| `MQV` | `MQVBasicAgreement` |
| `X25519` | `X25519Agreement`, `X25519KeyPairGenerator` |
| `X448` | `X448Agreement`, `X448KeyPairGenerator` |
| `XDH` | `XDHBasicAgreement`, `XDHUnifiedAgreement` |
| `ECVKO` | `ECVKOAgreement` |
| `EC` | `ECKeyPairGenerator` |
| `ML-KEM` | `MLKEMKeyPairGenerator`, `MLKEMGenerator`, `MLKEMExtractor` |
| `ML-DSA` | `MLDSAKeyPairGenerator`, `MLDSASigner`, `HashMLDSASigner` |
| `SLH-DSA` | `SLHDSAKeyPairGenerator`, `SLHDSASigner`, `HashSLHDSASigner` |
| `LMS` | `LMSKeyPairGenerator`, `LMSSigner`, `LMSContextBasedSigner`, `LMSContextBasedVerifier` |
| `HSS` | `HSSKeyPairGenerator`, `HSSSigner` |
| `XMSS` | `XMSSKeyPairGenerator`, `XMSSSigner` |
| `XMSSMT` | `XMSSMTKeyPairGenerator`, `XMSSMTSigner` |
| `FrodoKEM` | `FrodoKEMKeyPairGenerator`, `FrodoKEMGenerator`, `FrodoKEMExtractor` |
| `Classic-McEliece` | `CMCEKeyPairGenerator`, `CMCEKEMGenerator`, `CMCEKEMExtractor` |
| `HQC` | `HQCKeyPairGenerator`, `HQCKEMGenerator`, `HQCKEMExtractor` |
| `NTRU` | `NTRUKeyPairGenerator`, `NTRUKEMGenerator`, `NTRUKEMExtractor` |
| `NTRU+` | `NTRUPlusKeyPairGenerator`, `NTRUPlusKEMGenerator`, `NTRUPlusKEMExtractor` |
| `NTRU-LPRime` | `NTRULPRimeKeyPairGenerator` |
| `sntrup` | `SNTRUPrimeKeyPairGenerator` |
| `SABER` | `SABERKeyPairGenerator`, `SABERKEMGenerator`, `SABERKEMExtractor` |
| `SMAUG-T` | `SmaugTKeyPairGenerator`, `SmaugTKEMGenerator`, `SmaugTKEMExtractor` |
| `SPHINCS-256` | `SPHINCS256KeyPairGenerator`, `SPHINCS256Signer` |
| `SPHINCS+` | `SPHINCSPlusKeyPairGenerator`, `SPHINCSPlusSigner` |
| `Kyber` | `KyberKeyPairGenerator`, `KyberKEMGenerator`, `KyberKEMExtractor` |
| `Dilithium` | `DilithiumKeyPairGenerator`, `DilithiumSigner` |
| `AIMer` | `AIMerSigner` |
| `FAEST` | `FaestSigner` |
| `HAETAE` | `HAETAESigner` |
| `MAYO` | `MayoSigner` |
| `MQOM` | `MQOMSigner` |
| `QR-UOV` | `QRUOVSigner` |
| `SDitH` | `SDitHSigner` |
| `SNOVA` | `SnovaSigner` |
| `SQIsign` | `SQIsignSigner` |
| `UOV` | `UOVSigner` |
| `X-Wing` | `XWingKeyPairGenerator`, `XWingKEMGenerator`, `XWingKEMExtractor` |
| `HKDF` | `HKDFBytesGenerator` |
| `KDF1` | `KDF1BytesGenerator` |
| `KDF2` | `KDF2BytesGenerator` |
| `KDF-Counter` | `KDFCounterBytesGenerator` |
| `KDF-DoublePipeline` | `KDFDoublePipelineIterationBytesGenerator` |
| `KDF-Feedback` | `KDFFeedbackBytesGenerator` |
| `MGF1` | `MGF1BytesGenerator` |
| `PBKDF1` | `PKCS5S1ParametersGenerator` |
| `PBKDF2` | `PKCS5S2ParametersGenerator` |
| `PKCS12-KDF` | `PKCS12ParametersGenerator` |
| `OpenSSL-PBKDF` | `OpenSSLPBEParametersGenerator` |
| `scrypt` | `SCrypt` |
| `Argon2` | `Argon2BytesGenerator` |
| `bcrypt` | `BCrypt`, `OpenBSDBCrypt` |
| `HMAC` | `HMac`, `OldHMac` |
| `CMAC` | `CMac`, `CMacWithIV` |
| `GMAC` | `GMac` |
| `KGMAC` | `KGMac` |
| `KMAC` | `KMAC` |
| `Poly1305` | `Poly1305` |
| `SipHash` | `SipHash` |
| `SipHash128` | `SipHash128` |
| `CBC-MAC` | `CBCBlockCipherMac`, `BlockCipherMac` |
| `CFB-MAC` | `CFBBlockCipherMac`, `MacCFBBlockCipher` |
| `CBC` | `CBCBlockCipher`, `G3413CBCBlockCipher` |
| `CFB` | `CFBBlockCipher`, `G3413CFBBlockCipher`, `PGPCFBBlockCipher`, `OpenPGPCFBBlockCipher`, `GCFBBlockCipher` |
| `OFB` | `OFBBlockCipher`, `G3413OFBBlockCipher`, `GOFBBlockCipher` |
| `CTR` | `SICBlockCipher`, `G3413CTRBlockCipher` |
| `CCM` | `CCMBlockCipher` |
| `GCM` | `GCMBlockCipher` |
| `GCM-SIV` | `GCMSIVBlockCipher` |
| `EAX` | `EAXBlockCipher` |
| `OCB` | `OCBBlockCipher` |
| `CTS` | `NISTCTSBlockCipher`, `CTSBlockCipher`, `OldCTSBlockCipher` |
| `DSTU7624-CCM` | `KCCMBlockCipher` |
| `DSTU7624-GCM` | `KGCMBlockCipher` |
| `DSTU7624-CTR` | `KCTRBlockCipher` |
| `DSTU7624-XTS` | `KXTSBlockCipher` |
| `ChaCha20-Poly1305` | `ChaCha20Poly1305` |
| `XChaCha20-Poly1305` | `XChaCha20Poly1305` |
| `unspecified` | `GenericSigner`, `DSADigestSigner`, `PaddedBlockCipher`, `PaddedBufferedBlockCipher`, `BufferedBlockCipher`, `ShortenedDigest`, `NonMemoableDigest`, `BaseKDFBytesGenerator`, `EphemeralKeyPairGenerator`, `BouncyCastleProvider`, `BouncyCastleFipsProvider`, `BouncyCastlePQCProvider` |

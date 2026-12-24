# audio API inventory

28 public function/procedure declarations. Exact signatures are copied from [A2D.algoxh](../../../A2D.algoxh). This inventory is generated; semantic details must be checked against Rust before treating an entry as complete.

## `InitializeAudio`

**Signature:** `procedure InitializeAudio()`

**Purpose:** `InitializeAudio` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
InitializeAudio()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `CloseAudio`

**Signature:** `procedure CloseAudio()`

**Purpose:** `CloseAudio` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** none (procedure).

**Example call form:**

``algo
CloseAudio()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsAudioReady`

**Signature:** `function IsAudioReady(): boolean`

**Purpose:** `IsAudioReady` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsAudioReady()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `LoadSound`

**Signature:** `function LoadSound(path: string): Sound`

**Purpose:** `LoadSound` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** path: string

**Return:** `Sound`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
LoadSound(path)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsSoundReady`

**Signature:** `function IsSoundReady(sound: Sound): boolean`

**Purpose:** `IsSoundReady` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** sound: Sound

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsSoundReady(sound)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `UnloadSound`

**Signature:** `procedure UnloadSound(sound: Sound)`

**Purpose:** `UnloadSound` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** sound: Sound

**Return:** none (procedure).

**Example call form:**

``algo
UnloadSound(sound)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `PlaySound`

**Signature:** `function PlaySound(sound: Sound): SoundPlayback`

**Purpose:** `PlaySound` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** sound: Sound

**Return:** `SoundPlayback`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
PlaySound(sound)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `StopSound`

**Signature:** `procedure StopSound(playback: SoundPlayback)`

**Purpose:** `StopSound` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** playback: SoundPlayback

**Return:** none (procedure).

**Example call form:**

``algo
StopSound(playback)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `PauseSound`

**Signature:** `procedure PauseSound(playback: SoundPlayback)`

**Purpose:** `PauseSound` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** playback: SoundPlayback

**Return:** none (procedure).

**Example call form:**

``algo
PauseSound(playback)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ResumeSound`

**Signature:** `procedure ResumeSound(playback: SoundPlayback)`

**Purpose:** `ResumeSound` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** playback: SoundPlayback

**Return:** none (procedure).

**Example call form:**

``algo
ResumeSound(playback)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetSoundVolume`

**Signature:** `procedure SetSoundVolume(playback: SoundPlayback, volume: float)`

**Purpose:** `SetSoundVolume` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** playback: SoundPlayback, volume: float

**Return:** none (procedure).

**Example call form:**

``algo
SetSoundVolume(playback, volume)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetSoundPitch`

**Signature:** `procedure SetSoundPitch(playback: SoundPlayback, pitch: float)`

**Purpose:** `SetSoundPitch` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** playback: SoundPlayback, pitch: float

**Return:** none (procedure).

**Example call form:**

``algo
SetSoundPitch(playback, pitch)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetSoundPan`

**Signature:** `procedure SetSoundPan(playback: SoundPlayback, pan: float)`

**Purpose:** `SetSoundPan` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** playback: SoundPlayback, pan: float

**Return:** none (procedure).

**Example call form:**

``algo
SetSoundPan(playback, pan)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsSoundPlaying`

**Signature:** `function IsSoundPlaying(playback: SoundPlayback): boolean`

**Purpose:** `IsSoundPlaying` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** playback: SoundPlayback

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsSoundPlaying(playback)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `LoadMusic`

**Signature:** `function LoadMusic(path: string): Music`

**Purpose:** `LoadMusic` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** path: string

**Return:** `Music`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
LoadMusic(path)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsMusicReady`

**Signature:** `function IsMusicReady(music: Music): boolean`

**Purpose:** `IsMusicReady` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** music: Music

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsMusicReady(music)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `UnloadMusic`

**Signature:** `procedure UnloadMusic(music: Music)`

**Purpose:** `UnloadMusic` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** music: Music

**Return:** none (procedure).

**Example call form:**

``algo
UnloadMusic(music)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `PlayMusic`

**Signature:** `function PlayMusic(music: Music, looping: boolean): MusicPlayback`

**Purpose:** `PlayMusic` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** music: Music, looping: boolean

**Return:** `MusicPlayback`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
PlayMusic(music, looping)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `StopMusic`

**Signature:** `procedure StopMusic(playback: MusicPlayback)`

**Purpose:** `StopMusic` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** playback: MusicPlayback

**Return:** none (procedure).

**Example call form:**

``algo
StopMusic(playback)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `PauseMusic`

**Signature:** `procedure PauseMusic(playback: MusicPlayback)`

**Purpose:** `PauseMusic` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** playback: MusicPlayback

**Return:** none (procedure).

**Example call form:**

``algo
PauseMusic(playback)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `ResumeMusic`

**Signature:** `procedure ResumeMusic(playback: MusicPlayback)`

**Purpose:** `ResumeMusic` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** playback: MusicPlayback

**Return:** none (procedure).

**Example call form:**

``algo
ResumeMusic(playback)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetMusicVolume`

**Signature:** `procedure SetMusicVolume(playback: MusicPlayback, volume: float)`

**Purpose:** `SetMusicVolume` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** playback: MusicPlayback, volume: float

**Return:** none (procedure).

**Example call form:**

``algo
SetMusicVolume(playback, volume)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetMusicPitch`

**Signature:** `procedure SetMusicPitch(playback: MusicPlayback, pitch: float)`

**Purpose:** `SetMusicPitch` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** playback: MusicPlayback, pitch: float

**Return:** none (procedure).

**Example call form:**

``algo
SetMusicPitch(playback, pitch)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `IsMusicPlaying`

**Signature:** `function IsMusicPlaying(playback: MusicPlayback): boolean`

**Purpose:** `IsMusicPlaying` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** playback: MusicPlayback

**Return:** `boolean`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
IsMusicPlaying(playback)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetMusicTimePlayed`

**Signature:** `function GetMusicTimePlayed(playback: MusicPlayback): float`

**Purpose:** `GetMusicTimePlayed` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** playback: MusicPlayback

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetMusicTimePlayed(playback)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetMusicTimeLength`

**Signature:** `function GetMusicTimeLength(playback: MusicPlayback): float`

**Purpose:** `GetMusicTimeLength` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** playback: MusicPlayback

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetMusicTimeLength(playback)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `SetMasterVolume`

**Signature:** `procedure SetMasterVolume(volume: float)`

**Purpose:** `SetMasterVolume` is a public A2D procedure in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** volume: float

**Return:** none (procedure).

**Example call form:**

``algo
SetMasterVolume(volume)
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.

## `GetMasterVolume`

**Signature:** `function GetMasterVolume(): float`

**Purpose:** `GetMasterVolume` is a public A2D function in this subsystem. Concrete behavior is defined by native implementation.

**Parameters:** 

**Return:** `float`; exact meaning and failure behavior require implementation review.

**Example call form:**

``algo
GetMasterVolume()
`` 

Names in this call form stand for declared values of the listed types; it is not a complete program. See the subsystem tutorial for a runnable workflow. Check accepted ranges and initialization requirements in Rust before use.


export type SfxName = 'click' | 'clunk' | 'insert' | 'eject' | 'servo' | 'needle' | 'end';

const LEVELS: Record<SfxName, number> = {
  click: 0.22,
  clunk: 0.34,
  insert: 0.42,
  eject: 0.38,
  servo: 0.36,
  needle: 0.38,
  end: 0.28,
};

/**
 * Interface sounds are deliberately quiet and kept separate from the music
 * element. They can be switched off in settings.
 */
class SfxService {
  private enabled = true;
  private cache = new Map<string, HTMLAudioElement>();
  private motor: HTMLAudioElement | null = null;

  setEnabled(enabled: boolean): void {
    this.enabled = enabled;
    if (!enabled) this.stopMotor();
  }

  play(name: SfxName): void {
    if (!this.enabled) return;
    try {
      const audio = this.get(name);
      audio.currentTime = 0;
      audio.volume = LEVELS[name];
      void audio.play().catch(() => undefined);
    } catch {
      // Interface sound is never allowed to break an interaction.
    }
  }

  startMotor(): void {
    if (!this.enabled) return;
    try {
      if (!this.motor) {
        this.motor = new Audio('/sfx/motor.wav');
        this.motor.loop = true;
        this.motor.preload = 'auto';
      }
      this.motor.volume = 0.16;
      this.motor.currentTime = 0;
      void this.motor.play().catch(() => undefined);
    } catch {
      // ignore
    }
  }

  stopMotor(): void {
    if (!this.motor) return;
    try {
      this.motor.pause();
      this.motor.currentTime = 0;
    } catch {
      // ignore
    }
  }

  private get(name: SfxName): HTMLAudioElement {
    let audio = this.cache.get(name);
    if (!audio) {
      audio = new Audio(`/sfx/${name}.wav`);
      audio.preload = 'auto';
      this.cache.set(name, audio);
    }
    return audio;
  }
}

export const sfx = new SfxService();

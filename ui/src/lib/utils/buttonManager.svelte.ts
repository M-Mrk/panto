import type { ButtonKind, ButtonEvent } from "./data";

type callbackType = (event: ButtonEvent[]) => void;

export class ButtonManager {
  private buttonsMask = $state<number>(0);
  private callback: callbackType = () => { };

  constructor(callback: callbackType) {
    this.callback = callback
  }

  private kindToBitIdx(kind: ButtonKind): number {
    switch (kind) {
      case "primary": return 0;
      case "secondary": return 1;
      case "aux": return 2;
      case "fourth": return 3;
      case "fifth": return 4;
      case "eraser": return 5;
    }
  }

  private bitIdxToKind(idx: number): ButtonKind {
    switch (idx) {
      case 0: return "primary";
      case 1: return "secondary";
      case 2: return "aux";
      case 3: return "fourth";
      case 4: return "fifth";
      case 5: return "eraser";
    }

    throw new Error("Given index is out of range of bitmask");
  }

  private extractButtonKinds(mask: number): ButtonKind[] {
    let output: ButtonKind[] = [];

    for (let i = 0; i <= 5; i++) {
      const value = 2 ** i;
      if ((mask & value) === value) {
        const btnKind = this.bitIdxToKind(i);
        output.push(btnKind);
      }
    }

    return output;
  }

  private updateMask(newMask: number) {
    if (newMask === this.buttonsMask) {
      return null;
    }

    const changedButtons = this.extractButtonKinds(this.buttonsMask ^ newMask);
    const oldPressedButtons = this.extractButtonKinds(this.buttonsMask);

    let events: ButtonEvent[] = [];
    changedButtons.forEach(element => {
      if (oldPressedButtons.includes(element)) {
        events.push({ kind: element, interaction: "up" });
      } else {
        events.push({ kind: element, interaction: "down" });
      }
    });

    this.buttonsMask = newMask;
    this.callback(events);
  }

  updateFromMask(mask: number) {
    this.updateMask(mask)
  }

  updateFromEvent(newEvent: ButtonEvent) {
    const newValue = newEvent.interaction === "down";
    const bitIdx = this.kindToBitIdx(newEvent.kind);
    const changeMask = 1 << bitIdx;

    const newButtonsMask = newValue ? (this.buttonsMask | changeMask) : (this.buttonsMask & ~changeMask);
    this.updateMask(newButtonsMask);
  }

  checkPressed(kind: ButtonKind): boolean {
    return this.extractButtonKinds(this.buttonsMask).includes(kind);
  }
}

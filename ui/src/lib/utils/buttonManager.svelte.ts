import type { ButtonKind, ButtonMessage } from "./data";

class ButtonManager {
  private buttonsMask: number = 0;

  private extractButtonKinds(mask: number): ButtonKind[] {
    let output: ButtonKind[] = [];

    if ((mask & 1) === 1) {
      output.push("primary");
    }
    if ((mask & 2) === 2) {
      output.push("secondary");
    }
    if ((mask & 4) === 4) {
      output.push("aux");
    }
    if ((mask & 8) === 8) {
      output.push("fourth");
    }
    if ((mask & 16) === 16) {
      output.push("fifth");
    }
    if ((mask & 32) === 32) {
      output.push("eraser");
    }

    return output;
  }

  updateMask(newMask: number): null | ButtonMessage[] {
    if (newMask === this.buttonsMask) {
      return null;
    }

    const changedButtons = this.extractButtonKinds(this.buttonsMask ^ newMask);
    const oldPressedButtons = this.extractButtonKinds(this.buttonsMask);

    let output: ButtonMessage[] = [];
    changedButtons.forEach(element => {
      if (oldPressedButtons.includes(element)) {
        output.push({ kind: element, interaction: "up" });
      } else {
        output.push({ kind: element, interaction: "down" });
      }
    });

    this.buttonsMask = newMask;
    return output;
  }
}

export const buttonManager = new ButtonManager();

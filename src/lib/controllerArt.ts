import { EditionKey } from "./api";

import wuchangImg from "../assets/controllers/wuchang.png";
import zzzImg from "../assets/controllers/zzz.png";
import g7pro8kImg from "../assets/controllers/g7pro8k.png";
import whiteImg from "../assets/controllers/white.png";
import blackImg from "../assets/controllers/black.png";
import dragonsDogmaImg from "../assets/controllers/dragons-dogma.png";
import amazonImg from "../assets/controllers/amazon.png";
import gradientSilverImg from "../assets/controllers/gradient-silver.png";
import gradientPinkImg from "../assets/controllers/gradient-pink.png";
import silverImg from "../assets/controllers/silver.png";
import purpleImg from "../assets/controllers/purple.png";
import orangeImg from "../assets/controllers/orange.png";
import gradientGrayImg from "../assets/controllers/gradient-gray.png";
import aimlabsImg from "../assets/controllers/aimlabs.png";
import blueImg from "../assets/controllers/blue.png";
import sunsetBoulevardImg from "../assets/controllers/sunset-boulevard.png";
import oceanBreezeImg from "../assets/controllers/ocean-breeze.png";
import blackPinkImg from "../assets/controllers/black-pink.png";
import blackRedImg from "../assets/controllers/black-red.png";
import mechaBreakImg from "../assets/controllers/mecha-break.png";
import rulongImg from "../assets/controllers/rulong.png";

import dongleWuchangImg from "../assets/hardware/dongle-wuchang.png";
import dongleZzzImg from "../assets/hardware/dongle-zzz.png";
import dongleStockImg from "../assets/hardware/dongle-stock.png";
import dongle8kImg from "../assets/hardware/dongle-g7pro8k.png";
import usbcCableAsset from "../assets/hardware/usbc-cable.png";

export const usbcCableImg = usbcCableAsset;

export const STOCK_THEME_ART: Record<string, string> = {
  standard: whiteImg,
  white: whiteImg,
  black: blackImg,
  "dragons-dogma": dragonsDogmaImg,
  amazon: amazonImg,
  "gradient-silver": gradientSilverImg,
  "gradient-pink": gradientPinkImg,
  silver: silverImg,
  purple: purpleImg,
  orange: orangeImg,
  "gradient-gray": gradientGrayImg,
  aimlabs: aimlabsImg,
  blue: blueImg,
  "sunset-boulevard": sunsetBoulevardImg,
  "ocean-breeze": oceanBreezeImg,
  "black-pink": blackPinkImg,
  "black-red": blackRedImg,
  "mecha-break": mechaBreakImg,
  rulong: rulongImg,
};

export function getControllerArt(edition: EditionKey, selectedTheme = "standard"): string {
  switch (edition) {
    case "Wuchang":
      return wuchangImg;
    case "ZZZ":
      return zzzImg;
    case "G7Pro8K":
      return g7pro8kImg;
    case "Stock":
    default:
      return STOCK_THEME_ART[selectedTheme] ?? whiteImg;
  }
}

export function getDongleArt(edition: EditionKey): string {
  switch (edition) {
    case "Wuchang":
      return dongleWuchangImg;
    case "ZZZ":
      return dongleZzzImg;
    case "G7Pro8K":
      return dongle8kImg;
    case "Stock":
    default:
      return dongleStockImg;
  }
}

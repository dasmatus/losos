import {
  DEFAULT_TAG_BOT_COLOR,
  DEFAULT_TAG_BOT_ICON,
  TAG_BOT_COLORS,
  TAG_BOT_ICONS,
  type TagAssistant,
  type TagBotColor,
  type TagBotIcon,
} from "@/lib/api";
import { cn } from "@/lib/utils";
import { KeylineIcon, type IconComponent } from "@/lib/icon";
import { Bolt, BookOpen, Bot, Brain, Heart, Leaf, Moon, Shield, Sparkles, Star, Sun } from "@keyline-icons/react";

/* An assistant's mascot and colour, wherever it is drawn. */

/** One icon per mascot in backend/ai-core/src/tag/assistant.rs, same order. */
export const BotIcons: Record<TagBotIcon, IconComponent> = {
  star: Star,
  sparkles: Sparkles,
  bot: Bot,
  brain: Brain,
  robot: Bot,
  heart: Heart,
  leaf: Leaf,
  sun: Sun,
  moon: Moon,
  bolt: Bolt,
  book: BookOpen,
  shield: Shield,
};

/** Swatches mirror backend/ai-core/src/tag/assistant.rs. Static classes so the
 *  CSP's style-src never has to allow an inline style attribute. */
export const BotColors: Record<TagBotColor, string> = {
  black: "bg-[#262b31]",
  brown: "bg-[#8a5a3b]",
  red: "bg-[#b8443f]",
  orange: "bg-[#d4772c]",
  amber: "bg-[#c69a24]",
  green: "bg-[#2e7357]",
  teal: "bg-[#0e6e7d]",
  blue: "bg-[#2f5f9e]",
  purple: "bg-[#6a4c9c]",
  pink: "bg-[#c05f86]",
  grey: "bg-[#7b8793]",
};

export function colorOf(value: string | undefined): TagBotColor {
  return TAG_BOT_COLORS.find((color) => color === value) ?? DEFAULT_TAG_BOT_COLOR;
}

export function iconOf(value: string | undefined): TagBotIcon {
  return TAG_BOT_ICONS.find((icon) => icon === value) ?? DEFAULT_TAG_BOT_ICON;
}

/** An assistant's mascot on its colour, as a compact avatar. */
export function BotAvatar({ bot, className }: { bot: TagAssistant; className?: string }) {
  const color = colorOf(bot.color);
  const icon = iconOf(bot.icon);
  return (
    <span
      className={cn("inline-grid size-9 shrink-0 place-items-center rounded-full text-white", BotColors[color], className)}
      data-bot-color={color}
      data-bot-icon={icon}
      aria-hidden="true"
    >
      <KeylineIcon icon={BotIcons[icon]} size={18} strokeWidth={1.8} color="currentColor" />
    </span>
  );
}

/* The message catalogue: one module per area of the UI, merged here. Keys are
 * namespaced by their module ("home.…"), so no two areas claim one, and each
 * carries en, sk and de (define.ts). */

import access from "./access";
import account from "./account";
import ownFactors from "./own-factors";
import passwordRules from "./password-rules";
import passwordRuleExamples from "./password-rule-examples";
import codeAll from "./code-all";
import advanced from "./advanced";
import apps from "./apps";
import basic from "./basic";
import calendar from "./calendar";
import calls from "./calls";
import incomingCalls from "./incoming-calls";
import chat from "./chat";
import emoji from "./emoji";
import gifs from "./gifs";
import chatTags from "./chat-tags";
import secureChat from "./secure-chat";
import secureChatLaw from "./secure-chat-law";
import secureChatLawEea from "./secure-chat-law-eea";
import secureChatLawElsewhere from "./secure-chat-law-elsewhere";
import ci from "./ci";
import cloud from "./cloud-all";
import credentials from "./credentials";
import credentialsRqlite from "./credentials-rqlite";
import swarm from "./swarm-all";
import logs from "./logs";
import details from "./details";
import collab from "./collab";
import compose from "./compose";
import contacts from "./contacts";
import featureGroups from "./feature-groups";
import folds from "./folds";
import forum from "./forum";
import games from "./games";
import getApp from "./get-app";
import git from "./repos";
import tracker from "./tracker";
import trackerForm from "./tracker-form";
import gitReview from "./repos-more";
import gitInvited from "./repos-invited";
import home from "./home";
import homeDesk from "./home-desk";
import inference from "./inference";
import install from "./install";
import installWatch from "./install-watch";
import diagrams from "./diagrams";
import diagramsCards from "./diagrams-cards";
import diagramsErrors from "./diagrams-errors";
import diagramsOrder from "./diagrams-order";
import diagramsProps from "./diagrams-props";
import look from "./look";
import mail from "./mail";
import mention from "./mention";
import machines from "./machines-all";
import gatewayPasskey from "./gateway-passkey";
import gatewaySetup from "./gateway-setup";
import manage from "./manage";
import menu from "./menu";
import moderation from "./moderation";
import notes from "./notes";
import notifications from "./notifications";
import privacy from "./privacy";
import office from "./office";
import paper from "./paper";
import paperComments from "./paper-comments";
import paperFigures from "./paper-figures";
import paperPublish from "./paper-publish";
import paperTemplates from "./paper-templates";
import present from "./present";
import officeEmbeds from "./office-embeds";
import pages from "./pages";
import pagesDesk from "./pages-desk";
import palette from "./palette";
import features from "./features";
import managed from "./managed";
import meshSteps from "./mesh-steps";
import panes from "./panes";
import pictures from "./pictures";
import agents from "./agents";
import pins from "./pins";
import problems from "./problems";
import profile from "./profile";
import profilePage from "./profile-page";
import quick from "./quick";
import report from "./report";
import settings from "./settings";
import sheets from "./sheets";
import statistics from "./statistics-all";
import store from "./store-all";
import tag from "./tag";
import shell from "./shell";
import tv from "./tv";
import native from "./native";
import together from "./together";
import tour from "./tour";
import tourPeople from "./tour-people";
import userApps from "./user-apps";
import users from "./users";
import widgets from "./widgets";
import wiki from "./wiki";
import offline from "./offline";
import wizard from "./wizard";
import wizardPage from "./wizard-page";

export type { Entry, Plural, Text } from "./define";

export const MESSAGES = {
  ...shell,
  ...tv,
  ...home, ...homeDesk,
  ...offline, ...getApp,
  ...wizard, ...wizardPage,
  ...settings,
  ...sheets,
  ...features,
  ...managed,
  ...meshSteps,
  ...panes, ...featureGroups,
  ...inference,
  ...widgets,
  ...apps,
  ...userApps,
  ...cloud,
  ...collab,
  ...compose,
  ...notes,
  ...notifications,
  ...privacy,
  ...git,
  ...tracker, ...trackerForm,
  ...gitReview,
  ...gitInvited,
  ...install,
  ...installWatch,
  ...look,
  ...pictures,
  ...agents,
  ...details,
  ...report,
  ...machines,
  ...advanced,
  ...access,
  ...credentials,
  ...credentialsRqlite,
  ...swarm,
  ...logs,
  ...problems,
  ...users,
  ...moderation,
  ...account, ...ownFactors,
  ...passwordRules, ...passwordRuleExamples, ...codeAll,
  ...profile, ...profilePage,
  ...diagrams,
  ...diagramsCards,
  ...diagramsErrors,
  ...diagramsOrder,
  ...diagramsProps,
  ...tour, ...tourPeople,
  ...pages,
  ...pagesDesk,
  ...palette,
  ...pins, ...calls, ...incomingCalls,
  ...gatewayPasskey,
  ...gatewaySetup,
  ...manage,
  ...chat,
  ...emoji,
  ...gifs,
  ...secureChat,
  ...secureChatLaw,
  ...secureChatLawEea,
  ...secureChatLawElsewhere,
  ...chatTags,
  ...office,
  ...paper, ...paperComments, ...paperFigures,
  ...paperPublish,
  ...paperTemplates,
  ...present,
  ...officeEmbeds,
  ...mail,
  ...contacts,
  ...calendar,
  ...menu,
  ...ci,
  ...folds,
  ...forum,
  ...mention,
  ...games,
  ...together,
  ...quick,
  ...wiki,
  ...statistics,
  ...store,
  ...tag,
  ...native,
  ...basic,
};
export type MessageKey = keyof typeof MESSAGES;

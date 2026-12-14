// Entry for the vendored M3E bundle (vendor/m3e.js). Rebuild with `npm run vendor`.
// Only the components and icons Plume uses are imported, so esbuild tree-shakes the rest.

import "@m3e/web/theme";
import "@m3e/web/nav-rail";
import "@m3e/web/nav-bar";
import "@m3e/web/icon";
import "@m3e/web/icon-button";
import "@m3e/web/button";
import "@m3e/web/button-group";
import "@m3e/web/fab";
import "@m3e/web/tabs";
import "@m3e/web/dialog";
import "@m3e/web/shape";
import "@m3e/web/divider";
import "@m3e/web/card";
import "@m3e/web/loading-indicator";
import "@m3e/web/progress-indicator";
import "@m3e/web/menu";
import "@m3e/web/tooltip";
import "@m3e/web/textarea-autosize";
import "@m3e/web/list";
import "@m3e/web/chips";
import "@m3e/web/segmented-button";
import "@m3e/web/switch";
import "@m3e/web/heading";
import { M3eSnackbar } from "@m3e/web/snackbar";

// SVG icons (outlined variant, with filled data for toggles).
import "@m3e/icons/outlined/home";
import "@m3e/icons/outlined/search";
import "@m3e/icons/outlined/notifications";
import "@m3e/icons/outlined/mail";
import "@m3e/icons/outlined/bookmark";
import "@m3e/icons/outlined/person";
import "@m3e/icons/outlined/settings";
import "@m3e/icons/outlined/more_horiz";
import "@m3e/icons/outlined/edit";
import "@m3e/icons/outlined/favorite";
import "@m3e/icons/outlined/repeat";
import "@m3e/icons/outlined/chat_bubble";
import "@m3e/icons/outlined/bar_chart";
import "@m3e/icons/outlined/ios_share";
import "@m3e/icons/outlined/image";
import "@m3e/icons/outlined/gif";
import "@m3e/icons/outlined/mood";
import "@m3e/icons/outlined/location_on";
import "@m3e/icons/outlined/close";
import "@m3e/icons/outlined/arrow_back";
import "@m3e/icons/outlined/verified";
import "@m3e/icons/outlined/dark_mode";
import "@m3e/icons/outlined/light_mode";
import "@m3e/icons/outlined/brightness_auto";
import "@m3e/icons/outlined/palette";
import "@m3e/icons/outlined/trending_up";
import "@m3e/icons/outlined/format_quote";
import "@m3e/icons/outlined/calendar_month";
import "@m3e/icons/outlined/link";
import "@m3e/icons/outlined/schedule";
import "@m3e/icons/outlined/check";
import "@m3e/icons/outlined/menu";
import "@m3e/icons/outlined/menu_open";
import "@m3e/icons/outlined/group";
import "@m3e/icons/outlined/alternate_email";
import "@m3e/icons/outlined/tag";
import "@m3e/icons/outlined/add";
import "@m3e/icons/outlined/flag";
import "@m3e/icons/outlined/block";
import "@m3e/icons/outlined/delete";
import "@m3e/icons/outlined/visibility";
import "@m3e/icons/outlined/send";
import "@m3e/icons/outlined/celebration";
import "@m3e/icons/outlined/contrast";
import "@m3e/icons/outlined/logout";

// Small bridge so the Rust side can show snackbars without its own JS glue.
window.plumeSnackbar = (message, action, onAction) => {
  if (action) {
    M3eSnackbar.open(message, action, { duration: 4000, actionCallback: onAction ?? undefined });
  } else {
    M3eSnackbar.open(message, { duration: 3000 });
  }
};

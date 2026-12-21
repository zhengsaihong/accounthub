import { AccountList } from "./components/AccountList";
import { About } from "./components/About";

export default function App() {
  return window.__ACCOUNTHUB_VIEW__ === "about" ? <About /> : <AccountList />;
}

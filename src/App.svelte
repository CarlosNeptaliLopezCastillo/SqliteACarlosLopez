<script>
  import { Router, Route } from 'svelte-routing';
  import LoginPage from './components/LoginPage.svelte';
  import RegisterPage from './components/RegisterPage.svelte';
  import RecoverPasswordPage from './components/RecoverPasswordPage.svelte';
  import DashboardPage from './components/DashboardPage.svelte';
  import PatientFormPage from './components/PatientFormPage.svelte';
  import PatientListPage from './components/PatientListPage.svelte';
  import ReportsPage from './components/ReportsPage.svelte';
  import ExportDataPage from './components/ExportDataPage.svelte';

  // Global styles
  import '../src/styles/global.css';
</script>

<div class="min-h-screen bg-ecuador-yellow">
  <Router>
    <Route path="/" component={LoginPage} />
    <Route path="/login" component={LoginPage} />
    <Route path="/register" component={RegisterPage} />
    <Route path="/recover-password" component={RecoverPasswordPage} />
    <Route path="/dashboard" component={DashboardPage} />
    <Route path="/patient-form" component={PatientFormPage} />
    <Route path="/patient-list" component={PatientListPage} />
    <Route path="/reports" component={ReportsPage} />
    <Route path="/export-data" component={ExportDataPage} />
  </Router>
</div>
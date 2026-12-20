import { bootstrapApplication } from '@angular/platform-browser';
import { AppComponent } from './app/app.component';

// This app does not use zone.js. Angular 21 updates the page when a signal changes.
bootstrapApplication(AppComponent).catch(console.error);

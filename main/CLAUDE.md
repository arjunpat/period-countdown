# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Development Commands

### Build and Development
- `npm run dev` - Start development server with live reload (runs both source watch and live server)
- `npm run dev:src` - Watch and compile source files with webpack
- `npm run dev:start` - Start live server on localhost:8080
- `npm run build` - Build for production using webpack

### Project Structure
This is a period countdown application built with vanilla JavaScript and webpack. The application tracks school schedules and displays time remaining until the next period.

## Architecture Overview

### Core Components
- **Analytics** (`src/scripts/Analytics.js`) - Collects and sends usage analytics including performance metrics
- **Logger** (`src/scripts/Logger.js`) - Provides logging utilities with timing capabilities for debugging
- **PrefManager** (`src/scripts/PrefManager.js`) - Manages user preferences, themes, period names, and Google account data
- **RequestManager** (`src/scripts/RequestManager.js`) - Handles all API requests including school data, time sync, and analytics
- **ScheduleBuilder** (`src/scripts/ScheduleBuilder.js`) - Processes school schedule data and generates preset schedules with free period filtering
- **Storage** (`src/scripts/Storage.js`) - Manages localStorage operations for user preferences and settings
- **TimingEngine** (`src/scripts/TimingEngine.js`) - Heart of the application that calculates remaining time, manages schedule timeline, and handles time offset synchronization with server
- **TimingManager** (`src/scripts/TimingManager.js`) - Orchestrates the timing loop and manages school data loading
- **View** (`src/scripts/View.js`) - Handles all UI updates including canvas animation, notifications, and DOM manipulation
- **init** (`src/scripts/init.js`) - Application initialization and main rendering logic, sets up component relationships
- **extras** (`src/scripts/extras.js`) - Utility functions including extension detection, cloning, and greeting display

### Component Structure
- **Canvas** (`src/scripts/components/Canvas.js`) - Handles linear progress bar animation rendering (fills left to right)
- **Component** (`src/scripts/components/Component.js`) - Base component class for UI elements
- **Modal** (`src/scripts/components/Modal.js`) - Modal dialog functionality

### Key Features
- Real-time countdown display with linear progress bar animation
- Schedule parsing and timeline management
- Server time synchronization with offset calculation
- Google account integration for schedule access
- Notification system for period transitions
- Responsive design for both web and extension modes

### Data Flow
1. `TimingEngine` maintains a timeline of upcoming periods
2. `View` updates display elements based on timing calculations
3. `ScheduleBuilder` processes raw schedule data into usable format
4. Server time sync ensures accuracy across different devices

### Build System
- Uses webpack for module bundling
- Babel for ES6+ transpilation
- PostCSS for CSS processing
- Separate dev and production configurations

## Development Notes
- Extension mode is detected via `isExtn` flag
- Canvas animations use requestAnimationFrame for smooth linear progress rendering
- Time calculations use epoch milliseconds for precision
- Schedule data supports both single dates and date ranges
- Free periods can be filtered from schedules dynamically
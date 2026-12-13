Feature: Configuration environment overrides
  As Kanbus maintainers
  We need the process environment and .env files to override configuration the same way
  So both implementations load identical settings

  Scenario: A .env file supplies a setting the process environment lacks
    Given a Kanbus project with a configuration file
    And the environment variable KANBUS_REALTIME_BROKER is not set
    And a ".env" file that sets KANBUS_REALTIME_BROKER to "mqtt://dotenv.example:1883"
    When I load the configuration with the repository environment
    Then the realtime broker should be "mqtt://dotenv.example:1883"

  Scenario: The process environment wins over a .env file
    Given a Kanbus project with a configuration file
    And the environment variable KANBUS_REALTIME_BROKER is set to "mqtt://process.example:1883"
    And a ".env" file that sets KANBUS_REALTIME_BROKER to "mqtt://dotenv.example:1883"
    When I load the configuration with the repository environment
    Then the realtime broker should be "mqtt://process.example:1883"

  Scenario: Realtime and overlay environment overrides apply consistently
    Given a Kanbus project with a configuration file
    And the environment variable KANBUS_REALTIME_TRANSPORT is set to "mqtt"
    And the environment variable KANBUS_REALTIME_BROKER is set to "mqtt://127.0.0.1:1883"
    And the environment variable KANBUS_REALTIME_AUTOSTART is set to "false"
    And the environment variable KANBUS_OVERLAY_ENABLED is set to "false"
    And the environment variable KANBUS_OVERLAY_TTL_S is set to "120"
    When I load the configuration
    Then the realtime transport should be "mqtt"
    And the realtime broker should be "mqtt://127.0.0.1:1883"
    And the realtime autostart should be false
    And the overlay enabled should be false
    And the overlay ttl should be 120

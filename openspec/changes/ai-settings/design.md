# Design: Honest AI Settings

## Which features are shown

The app has a list of the capabilities that it uses. The settings show these only, and for each the
providers that support it. The app registers Ollama only. The code of the ONNX, denoise, and test
providers stays for later features and tests.

## Ollama

The address and model belong to the provider's configuration in the settings. The provider is created
again after each change, so creating it must be cheap: it creates its HTTP client when it is needed.

Ollama adds `:latest` to names of models without a tag. The check compares names in the same way.

## Other computers

Ollama can run on another computer. Then photos leave this one, so the provider counts as remote unless
its address is a loopback address. The user must allow this for the address, and changing the address
takes the permission back. Requests to this computer never go through a proxy.

## Background tasks

The runtime supports network and timers now, and a panic in asynchronous work is reported as an error,
like for other tasks. Photos are reduced to 1024 pixels and sent one after another. Otherwise all requests
would wait for the same model, and the last ones would reach the time limit.

## Names in the settings file

Capabilities were stored as `autotagging`, but the registry and the documentation use `auto_tagging`.
The old name is converted when the settings are loaded. Choices without an effect are dropped.

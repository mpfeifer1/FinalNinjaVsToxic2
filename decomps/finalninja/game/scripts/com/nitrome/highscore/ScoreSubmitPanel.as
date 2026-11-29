package com.nitrome.highscore
{
   import com.nitrome.game.Score;
   import flash.display.MovieClip;
   import flash.events.Event;
   import flash.events.IOErrorEvent;
   import flash.events.KeyboardEvent;
   import flash.net.URLLoader;
   import flash.net.URLRequest;
   import flash.net.URLRequestMethod;
   import flash.net.URLVariables;
   import flash.text.TextField;
   import flash.ui.Keyboard;
   
   public class ScoreSubmitPanel extends MovieClip
   {
      
      private var submitted:Boolean;
      
      private var submit_loader:URLLoader;
      
      public var _submit_button:SubmitButton;
      
      public var loading_black:MovieClip;
      
      private var submit_button:SubmitButton;
      
      public var A:LetterButton;
      
      public var B:LetterButton;
      
      public var _clear_button:ClearButton;
      
      public var D:LetterButton;
      
      public var E:LetterButton;
      
      public var F:LetterButton;
      
      public var G:LetterButton;
      
      public var H:LetterButton;
      
      public var I:LetterButton;
      
      public var J:LetterButton;
      
      public var K:LetterButton;
      
      public var L:LetterButton;
      
      public var M:LetterButton;
      
      public var N:LetterButton;
      
      public var O:LetterButton;
      
      public var P:LetterButton;
      
      public var Q:LetterButton;
      
      public var R:LetterButton;
      
      public var T:LetterButton;
      
      public var U:LetterButton;
      
      public var V:LetterButton;
      
      public var W:LetterButton;
      
      public var X:LetterButton;
      
      public var Y:LetterButton;
      
      public var Z:LetterButton;
      
      public var C:LetterButton;
      
      private var score_text:TextField;
      
      public var _score_text:TextField;
      
      private var name_text:TextField;
      
      public var _name_text:TextField;
      
      private const MAX_LENGTH:Number = 10;
      
      private var submit_request:URLRequest;
      
      public var S:LetterButton;
      
      private var loading_clip:MovieClip;
      
      private var submit_vars:URLVariables;
      
      public function ScoreSubmitPanel()
      {
         super();
         if(NitromeGame.isAtURL(NitromeGame.NITROME))
         {
            this.submit_button = getChildByName("_submit_button") as SubmitButton;
            this.name_text = getChildByName("_name_text") as TextField;
            this.score_text = getChildByName("_score_text") as TextField;
            this.submitted = false;
            addEventListener(Event.ADDED_TO_STAGE,this.init);
         }
         else
         {
            gotoAndStop("hide");
         }
      }
      
      private function init(param1:Event) : void
      {
         this.score_text.text = "YOUR SCORE IS " + Score.value;
         trace(this.score_text.text);
         stage.addEventListener(KeyboardEvent.KEY_DOWN,this.keyPressed);
         param1.target.removeEventListener(Event.ADDED_TO_STAGE,this.init);
      }
      
      public function addLetter(param1:String) : void
      {
         var _loc3_:String = null;
         var _loc2_:String = this.name_text.text;
         if(_loc2_.length < this.MAX_LENGTH)
         {
            param1 = param1.toUpperCase();
            _loc3_ = _loc2_ + param1;
            this.name_text.text = _loc3_;
            this.submit_button.enable();
         }
      }
      
      private function keyPressed(param1:KeyboardEvent) : void
      {
         var _loc2_:int = int(param1.charCode);
         if(_loc2_ >= 65 && _loc2_ <= 90 || _loc2_ >= 97 && _loc2_ <= 122)
         {
            this.addLetter(String.fromCharCode(_loc2_));
         }
         if(param1.keyCode == Keyboard.BACKSPACE || param1.keyCode == Keyboard.DELETE)
         {
            this.clearName();
         }
      }
      
      public function submitScore() : void
      {
         stage.removeEventListener(KeyboardEvent.KEY_DOWN,this.keyPressed);
         var _loc1_:String = this.name_text.text;
         if(_loc1_ != "")
         {
            this.submit_loader = new URLLoader();
            this.submit_vars = new URLVariables();
            this.submit_request = new URLRequest(NitromeGame.SUBMIT_URL);
            this.submit_request.method = URLRequestMethod.POST;
            this.submit_request.data = this.submit_vars;
            this.submit_loader.addEventListener(Event.COMPLETE,this.submitSuccessful);
            this.submit_loader.addEventListener(IOErrorEvent.IO_ERROR,this.submitFailed);
            this.submit_vars.data_string = NitromeGame.getScoreData(Score.value,_loc1_);
            this.submit_vars.time_based = "0";
            this.submit_request.data = this.submit_vars;
            this.submit_loader.load(this.submit_request);
         }
         else
         {
            this.loading_black.gotoAndPlay(2);
         }
      }
      
      private function submitSuccessful(param1:Event) : void
      {
         trace("Score submitted");
         this.loading_black.gotoAndPlay(2);
      }
      
      private function submitFailed(param1:IOErrorEvent) : void
      {
         trace("Submit score failed: " + param1.text);
         trace();
         this.loading_black.gotoAndPlay(2);
      }
      
      public function clearName() : void
      {
         this.submit_button.disable();
         this.name_text.text = "";
      }
   }
}


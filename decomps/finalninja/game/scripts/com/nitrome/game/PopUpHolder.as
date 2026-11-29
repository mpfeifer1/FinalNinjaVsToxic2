package com.nitrome.game
{
   import flash.display.MovieClip;
   import flash.events.Event;
   import flash.ui.Keyboard;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1897")]
   public class PopUpHolder extends MovieClip
   {
      
      public var key_pressed:Boolean;
      
      public var popup_clip:MovieClip;
      
      private var popup_id:String;
      
      private var action_performed:Boolean;
      
      public function PopUpHolder()
      {
         super();
         addFrameScript(0,this.frame1,1,this.frame2,9,this.frame10);
         addEventListener(Event.ENTER_FRAME,this.onEnterFrame,false,0,true);
      }
      
      internal function frame2() : *
      {
         this.popup_clip.gotoAndStop(this.popup_id);
      }
      
      public function hidePopUp() : void
      {
         gotoAndPlay("out");
      }
      
      internal function frame1() : *
      {
         this.popup_clip.gotoAndStop("wait");
         stop();
      }
      
      internal function frame10() : *
      {
         stop();
      }
      
      public function onEnterFrame(param1:Event) : void
      {
         if(currentFrame == NitromeGame.POPUP_HOLDER_FRAME && Key.isDown(Keyboard.SPACE) && !this.key_pressed && !this.action_performed)
         {
            this.key_pressed = true;
            if(this.popup_id == "level_complete")
            {
               this.popup_clip.next_level_button.doStuff();
            }
            else if(this.popup_id == "game_over")
            {
               this.popup_clip.try_again_button.doStuff();
            }
            else if(this.popup_id == "final_level_complete")
            {
               this.popup_clip.continue_end_button.doStuff();
            }
            this.action_performed = true;
         }
         if(currentFrame == NitromeGame.POPUP_HOLDER_FRAME && !Key.isDown(Keyboard.SPACE))
         {
            this.key_pressed = false;
         }
      }
      
      public function launchPopUp(param1:String) : void
      {
         this.popup_id = param1;
         this.key_pressed = false;
         this.action_performed = false;
         gotoAndPlay(2);
      }
   }
}


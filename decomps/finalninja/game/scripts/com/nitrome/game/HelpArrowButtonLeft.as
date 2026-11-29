package com.nitrome.game
{
   import flash.display.MovieClip;
   import flash.events.MouseEvent;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1808")]
   public class HelpArrowButtonLeft extends SimpleButton
   {
      
      public function HelpArrowButtonLeft()
      {
         super();
         addFrameScript(0,this.frame1);
      }
      
      override public function onClick(param1:MouseEvent) : void
      {
         super.onClick(param1);
         (parent as MovieClip).gotoAndStop((parent as MovieClip).currentFrame == 1 ? (parent as MovieClip).totalFrames : (parent as MovieClip).currentFrame - 1);
      }
      
      internal function frame1() : *
      {
         stop();
      }
   }
}

